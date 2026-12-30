use prost::Message;
use teak_messages::WheelDelta;

#[test]
fn wheel_delta_decodes_original_field_numbers_and_types() {
    let frame: &[u8] = &[
        0x08, 10, // stamp_ms
        0x11, 0, 0, 0, 0, 0, 0, 0xf0, 0x3f, // left_m
        0x19, 0, 0, 0, 0, 0, 0, 0, 0x40, // right_m
        0x20, 5, // start_ms
    ];
    let sample = WheelDelta::decode(frame).unwrap();
    assert_eq!(sample.stamp_ms, 10);
    assert_eq!(sample.left_m, 1.0);
    assert_eq!(sample.right_m, 2.0);
    assert_eq!(sample.start_ms, 5);
}
