use dust_dds::infrastructure::{
    qos::{DataReaderQos, DataWriterQos},
    qos_policy::{
        HistoryQosPolicy, HistoryQosPolicyKind, ReliabilityQosPolicy, ReliabilityQosPolicyKind,
    },
    time::{Duration, DurationKind},
};
use std::num::NonZeroU32;

#[derive(Clone, Copy, Default)]
pub enum Reliability {
    #[default]
    Reliable,
    BestEffort,
}

pub struct DdsConfig {
    pub domain_id: i32,
    pub reliability: Reliability,
    pub history_depth: NonZeroU32,
}

impl DdsConfig {
    fn reliability(&self) -> ReliabilityQosPolicy {
        ReliabilityQosPolicy {
            kind: match self.reliability {
                Reliability::Reliable => ReliabilityQosPolicyKind::Reliable,
                Reliability::BestEffort => ReliabilityQosPolicyKind::BestEffort,
            },
            max_blocking_time: DurationKind::Finite(Duration::new(1, 0)),
        }
    }

    fn history(&self) -> HistoryQosPolicy {
        HistoryQosPolicy {
            kind: HistoryQosPolicyKind::KeepLast(self.history_depth.get()),
        }
    }

    pub(crate) fn reader(&self) -> DataReaderQos {
        DataReaderQos {
            reliability: self.reliability(),
            history: self.history(),
            ..Default::default()
        }
    }

    pub(crate) fn writer(&self) -> DataWriterQos {
        DataWriterQos {
            reliability: self.reliability(),
            history: self.history(),
            ..Default::default()
        }
    }
}

impl Default for DdsConfig {
    fn default() -> Self {
        Self {
            domain_id: 0,
            reliability: Reliability::Reliable,
            history_depth: NonZeroU32::new(16).unwrap(),
        }
    }
}
