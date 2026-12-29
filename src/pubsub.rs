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
    subscribers: Mutex<Vec<Weak<Queue<T>>>>,
}

impl<T> Default for Topic<T> {
    fn default() -> Self {
        Self {
            subscribers: Mutex::default(),
        }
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
        let mut subscribers = self.subscribers.lock().unwrap();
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
}

pub struct Publisher<T>(Arc<Topic<T>>);

impl<T> Publisher<T> {
    pub fn publish(&self, message: T) -> Delivery {
        let message = Arc::new(message);
        let mut report = Delivery::default();
        // Release the registry lock before touching queues or dropping user data.
        let queues: Vec<_> = self
            .0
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
