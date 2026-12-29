# teak

Teak is a Rust project for building robotics software. Version 0.1.0 provides
`TopicName` for parsing, validating, and formatting absolute topic names.

```rust
use teak::TopicName;

fn main() -> Result<(), teak::TopicNameError> {
    let topic: TopicName = "/robot/lidar/scan".parse()?;
    println!("{topic}");
    Ok(())
}
```

Names begin with a slash and contain one or more nonempty segments. Each
segment starts with an ASCII letter or underscore and continues with ASCII
letters, digits, or underscores. Parsing preserves the original spelling.
For example, `/robot_1/pose` is valid, while `/robot//pose` and `/1robot` are rejected.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
