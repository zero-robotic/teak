use dust_dds::{
    domain::{
        domain_participant::DomainParticipant, domain_participant_factory::DomainParticipantFactory,
    },
    infrastructure::{error::DdsResult, qos::QosKind, status::NO_STATUS},
    publication::publisher::Publisher,
    subscription::subscriber::Subscriber,
};

pub struct Participant {
    pub domain: DomainParticipant,
    pub publisher: Publisher,
    pub subscriber: Subscriber,
}

fn close(domain: &DomainParticipant) {
    let _ = domain.delete_contained_entities();
    let _ = DomainParticipantFactory::get_instance().delete_participant(domain);
}

impl Participant {
    pub fn new(domain_id: i32) -> DdsResult<Self> {
        let domain = DomainParticipantFactory::get_instance().create_participant(
            domain_id,
            QosKind::Default,
            None,
            NO_STATUS,
        )?;
        let (publisher, subscriber) = domain
            .create_publisher(QosKind::Default, None, NO_STATUS)
            .and_then(|publisher| {
                let subscriber = domain.create_subscriber(QosKind::Default, None, NO_STATUS)?;
                Ok((publisher, subscriber))
            })
            .inspect_err(|_| close(&domain))?;
        Ok(Self {
            domain,
            publisher,
            subscriber,
        })
    }
}

impl Drop for Participant {
    fn drop(&mut self) {
        close(&self.domain);
    }
}
