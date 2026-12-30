use std::{
    io::{Cursor, ErrorKind},
    num::NonZeroUsize,
    sync::Arc,
};
use teak_middleware::{Overflow, ProtobufCodec, Runtime, transport};

#[test]
fn endpoints_share_type_and_payload_but_have_independent_queues() {
    let rt = Runtime::default();
    let name = "/robot/state"
        .parse::<teak_middleware::TopicName>()
        .unwrap();
    let topic = rt.topic::<i32>(name.clone()).unwrap();
    assert!(rt.topic::<u32>(name.clone()).is_err());
    let publisher = rt.topic::<i32>(name).unwrap().publisher();
    let first = topic.subscribe(NonZeroUsize::MIN, Overflow::DropNewest);
    let latest = topic.subscribe(NonZeroUsize::MIN, Overflow::DropOldest);
    assert_eq!(publisher.publish(0).delivered, 2);
    assert!(Arc::ptr_eq(
        &first.try_recv().unwrap(),
        &latest.try_recv().unwrap()
    ));
    publisher.publish(1);
    let report = publisher.publish(2);
    assert_eq!((report.delivered, report.dropped), (1, 2));
    assert_eq!(first.try_recv().as_deref(), Some(&1));
    assert_eq!(latest.try_recv().as_deref(), Some(&2));
    drop(latest);
    assert_eq!(publisher.publish(3).delivered, 1);
}

#[test]
fn stream_preserves_boundaries_and_reports_bad_frames() {
    let mut frames = Vec::new();
    let mut scratch = Vec::new();
    for x in [0u32, 150] {
        transport::write_message(&mut frames, &ProtobufCodec, &x, &mut scratch).unwrap();
    }
    let mut input = Cursor::new(frames);
    for expected in [Some(0u32), Some(150), None] {
        assert_eq!(
            transport::read_message(&mut input, &ProtobufCodec).unwrap(),
            expected
        );
    }
    for (bad, error) in [
        (&[0, 0][..], ErrorKind::UnexpectedEof),
        (&[0, 0, 0, 2, 8], ErrorKind::UnexpectedEof),
        (&[0, 0, 0, 1, 8], ErrorKind::InvalidData),
        (&[255, 255, 255, 255], ErrorKind::InvalidData),
    ] {
        assert_eq!(
            transport::read_message::<u32, _>(bad, &ProtobufCodec)
                .unwrap_err()
                .kind(),
            error
        );
    }
}
