use crate::{TopicName, Transport, TransportWriter};
use std::{
    collections::VecDeque,
    num::NonZeroUsize,
    sync::{Arc, Mutex, Weak},
};

#[derive(Clone, Copy, Debug)]
pub enum Overflow {
    DropOldest,
    DropNewest,
}

struct Queue<T> {
    items: Mutex<VecDeque<Arc<T>>>,
    capacity: NonZeroUsize,
    overflow: Overflow,
}

pub struct Subscriber<T>(Arc<Queue<T>>);

impl<T> Subscriber<T> {
    pub fn try_recv(&self) -> Option<Arc<T>> {
        self.0.items.lock().unwrap().pop_front()
    }
}

pub struct Topic<T> {
    queues: Arc<Queues<T>>,
    writer: Option<TransportWriter<T>>,
}

struct Queues<T> {
    subscribers: Mutex<Vec<Weak<Queue<T>>>>,
}

impl<T> Default for Topic<T> {
    fn default() -> Self {
        Self {
            queues: Arc::new(Queues {
                subscribers: Mutex::default(),
            }),
            writer: None,
        }
    }
}

impl<T: Send + Sync + 'static> Topic<T> {
    pub(crate) fn connect<B: Transport<T>>(
        backend: &B,
        name: &TopicName,
    ) -> Result<Self, B::Error> {
        let mut topic = Self::default();
        let queues = topic.queues.clone();
        topic.writer = backend.open(
            name,
            Box::new(move |message| {
                queues.deliver(message);
            }),
        )?;
        Ok(topic)
    }
}

impl<T> Topic<T> {
    pub fn publisher(self: &Arc<Self>) -> Publisher<T> {
        Publisher(self.clone())
    }

    pub fn subscribe(&self, capacity: NonZeroUsize, overflow: Overflow) -> Subscriber<T> {
        let queue = Arc::new(Queue {
            items: Mutex::default(),
            capacity,
            overflow,
        });
        let mut subscribers = self.queues.subscribers.lock().unwrap();
        subscribers.retain(|entry| entry.strong_count() > 0);
        subscribers.push(Arc::downgrade(&queue));
        Subscriber(queue)
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Delivery {
    /// Number of queues that accepted this sample.
    pub delivered: usize,
    /// Number of samples discarded across queues, including displaced older samples.
    pub dropped: usize,
    /// Synchronous backend failure. Counts above cover local queues only.
    pub transport_error: Option<String>,
}

pub struct Publisher<T>(Arc<Topic<T>>);

impl<T> Publisher<T> {
    pub fn publish(&self, message: T) -> Delivery {
        let error = self
            .0
            .writer
            .as_ref()
            .and_then(|write| write(&message).err());
        let mut report = self.0.queues.deliver(message);
        report.transport_error = error;
        report
    }
}

impl<T> Queues<T> {
    fn deliver(&self, message: T) -> Delivery {
        let message = Arc::new(message);
        let mut report = Delivery::default();
        // Release the registry lock before touching queues or dropping user data.
        let queues: Vec<_> = self
            .subscribers
            .lock()
            .unwrap()
            .iter()
            .filter_map(Weak::upgrade)
            .collect();
        for queue in queues {
            let mut items = queue.items.lock().unwrap();
            let mut evicted = None;
            if items.len() == queue.capacity.get() {
                report.dropped += 1;
                match queue.overflow {
                    Overflow::DropNewest => continue,
                    Overflow::DropOldest => evicted = items.pop_front(),
                }
            }
            items.push_back(message.clone());
            drop(items);
            drop(evicted);
            report.delivered += 1;
        }
        report
    }
}
