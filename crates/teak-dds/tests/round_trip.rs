use std::{
    env,
    num::NonZeroUsize,
    process::{Child, Command},
    thread,
    time::{Duration, Instant},
};
use teak::{Overflow, Runtime, Subscriber};
use teak_dds::{DdsConfig, DdsTransport};
use teak_messages::WheelDelta;

fn receive(rx: &Subscriber<WheelDelta>, timeout: Duration) -> Option<WheelDelta> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Some(sample) = rx.try_recv() {
            return Some(*sample);
        }
        thread::yield_now();
    }
    None
}

struct Peer(Child);

impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "requires DDS multicast and two local processes"]
fn round_trip() {
    let peer = env::var("TEAK_TEST_DOMAIN").ok();
    let domain_id = peer.as_ref().map_or_else(
        || (std::process::id() % 100 + 1) as i32,
        |id| id.parse().unwrap(),
    );
    let backend = DdsTransport::new(DdsConfig {
        domain_id,
        ..Default::default()
    })
    .unwrap();
    let rt = Runtime::builder().transport(backend).build();
    let ping = rt
        .topic::<WheelDelta>("/test/ping".parse().unwrap())
        .unwrap();
    let pong = rt
        .topic::<WheelDelta>("/test/pong".parse().unwrap())
        .unwrap();
    let subscribe =
        |topic: &teak::Topic<WheelDelta>| topic.subscribe(NonZeroUsize::MIN, Overflow::DropOldest);
    if peer.is_some() {
        let rx = subscribe(&ping);
        let tx = pong.publisher();
        loop {
            let request = receive(&rx, Duration::from_secs(15)).expect("request timeout");
            assert_eq!(tx.publish(request).transport_error, None);
        }
    }

    let rx = subscribe(&pong);
    let tx = ping.publisher();
    let _peer = Peer(
        Command::new(env::current_exe().unwrap())
            .args(["--ignored", "--exact", "round_trip"])
            .env("TEAK_TEST_DOMAIN", domain_id.to_string())
            .spawn()
            .unwrap(),
    );
    let local = ping.subscribe(NonZeroUsize::new(4).unwrap(), Overflow::DropOldest);
    let mut request = WheelDelta {
        stamp_ms: 1000,
        start_ms: 900,
        left_m: 0.1,
        right_m: 0.2,
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert_eq!(tx.publish(request).transport_error, None);
        if receive(&rx, Duration::from_millis(100)) == Some(request) {
            break;
        }
        assert!(Instant::now() < deadline, "DDS discovery timeout");
    }
    // Drain the local discovery sample before checking for duplicate echoes.
    while local.try_recv().is_some() {}
    let mut times = Vec::new();
    for i in 0..1100 {
        request.stamp_ms += 1;
        let start = Instant::now();
        assert_eq!(tx.publish(request).transport_error, None);
        assert_eq!(receive(&rx, Duration::from_secs(2)), Some(request));
        let elapsed = start.elapsed();
        assert_eq!(local.try_recv().as_deref(), Some(&request));
        assert!(local.try_recv().is_none());
        if i >= 100 {
            times.push(elapsed);
        }
    }
    times.sort();
    println!(
        "1000 round trips: median {:?}, p95 {:?}, p99 {:?}",
        times[499], times[949], times[989]
    );
}
