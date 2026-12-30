use teak_middleware::{Node, NodeError};

#[test]
fn nodes_share_the_default_context_until_shutdown() {
    assert!(Node::new("").is_err());
    assert!(Node::new("bad/name").is_err());
    let sensor = Node::new("sensor").unwrap();
    assert_eq!(sensor.name(), "sensor");
    let tx = sensor.create_publisher::<u64>("/tick").unwrap();

    // Eager initialization after implicit setup must preserve existing topics.
    teak_middleware::init().unwrap();
    let monitor = std::thread::spawn(|| Node::new("monitor").unwrap())
        .join()
        .unwrap();
    assert!(matches!(
        monitor.create_subscriber::<String>("/tick"),
        Err(NodeError::TypeMismatch(_))
    ));
    let rx = monitor.create_subscriber::<u64>("/tick").unwrap();
    tx.publish(1);
    tx.publish(2);
    assert_eq!(rx.try_recv().as_deref(), Some(&2));

    teak_middleware::shutdown();
    let next = Node::new("next").unwrap();
    let isolated = next.create_subscriber::<u64>("/tick").unwrap();
    tx.publish(3);
    assert_eq!(rx.try_recv().as_deref(), Some(&3));
    assert!(isolated.try_recv().is_none());
    teak_middleware::shutdown();
}
