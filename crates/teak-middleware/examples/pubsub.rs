use teak_middleware::Node;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let clock = Node::new("clock")?;
    let monitor = Node::new("monitor")?;
    let publisher = clock.create_publisher::<u64>("/robot/tick")?;
    let subscriber = monitor.create_subscriber::<u64>("/robot/tick")?;
    publisher.publish(42);
    assert_eq!(subscriber.try_recv().as_deref(), Some(&42));
    Ok(())
}
