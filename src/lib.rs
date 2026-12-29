//! Shared primitives for Teak robot applications.
//!
//! ```
//! use teak::TopicName;
//!
//! let topic: TopicName = "/robot/lidar/scan".parse()?;
//! assert_eq!(topic.as_str(), "/robot/lidar/scan");
//! # Ok::<(), teak::TopicNameError>(())
//! ```

use std::{error::Error, fmt, str::FromStr};

/// An absolute topic name, such as `/robot/lidar/scan`.
///
/// A name consists of one or more slash-separated segments after a leading
/// slash. Each segment begins with an ASCII letter or underscore, followed by
/// ASCII letters, digits or underscores. Input is validated without normalization.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TopicName(String);

impl TopicName {
    /// Returns the validated name, including its leading slash.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for TopicName {
    type Err = TopicNameError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let path = input.strip_prefix('/').ok_or(TopicNameError::MissingRoot)?;
        for segment in path.split('/') {
            let mut bytes = segment.bytes();
            let first = bytes.next().ok_or(TopicNameError::EmptySegment)?;
            if !(first.is_ascii_alphabetic() || first == b'_') {
                return Err(TopicNameError::InvalidStart);
            }
            if !bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') {
                return Err(TopicNameError::InvalidCharacter);
            }
        }
        Ok(Self(input.to_owned()))
    }
}

impl fmt::Display for TopicName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The reason an input could not be parsed as a Teak topic name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TopicNameError {
    /// The input did not begin with a slash.
    MissingRoot,
    /// A segment was empty, including a trailing slash or the bare root.
    EmptySegment,
    /// A segment started with something other than an ASCII letter or underscore.
    InvalidStart,
    /// A subsequent character was not an ASCII letter, digit or underscore.
    InvalidCharacter,
}

impl fmt::Display for TopicNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingRoot => "topic name must start with '/'",
            Self::EmptySegment => "topic name contains an empty segment",
            Self::InvalidStart => "topic segment must start with an ASCII letter or '_'",
            Self::InvalidCharacter => "topic segment contains a character outside [A-Za-z0-9_]",
        })
    }
}

impl Error for TopicNameError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names_round_trip() {
        for name in ["/a", "/_", "/_private/sensor_2", "/Robot1/lidar/scan"] {
            let topic: TopicName = name.parse().unwrap();
            assert_eq!(topic.as_str(), name);
            assert_eq!(topic.to_string(), name);
        }
    }

    #[test]
    fn malformed_names_report_the_cause() {
        use TopicNameError::*;
        for (name, error) in [
            ("", MissingRoot),
            ("robot/pose", MissingRoot),
            ("/", EmptySegment),
            ("/pose/", EmptySegment),
            ("/robot//pose", EmptySegment),
            ("/robot/1st", InvalidStart),
            ("/pose-x", InvalidCharacter),
            ("/a/电机", InvalidStart),
            ("/aé", InvalidCharacter),
            ("/a b", InvalidCharacter),
        ] {
            assert_eq!(name.parse::<TopicName>(), Err(error), "{name:?}");
        }
    }
}
