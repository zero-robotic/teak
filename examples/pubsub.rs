use std::num::NonZeroUsize;
use teak::{Overflow, Runtime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = Runtime::default();
    let topic = runtime.topic::<u64>("/robot/tick".parse()?)?;
    let subscriber = topic.subscribe(NonZeroUsize::MIN, Overflow::DropOldest);
    topic.publisher().publish(42);
    assert_eq!(subscriber.try_recv().as_deref(), Some(&42));
    Ok(())
}
