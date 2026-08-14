//! Shared types used across the kernel and GUI.

use serde::{Deserialize, Serialize};

/// Generation scope — create new or modify existing.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum GenScope {
    Greenfield,
    Brownfield,
}

/// Generation length — how much content to produce.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum GenLength {
    Minimal,
    Standard,
    Detailed,
    Comprehensive,
}

/// Generation style — the visual tone.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum GenStyle {
    Clean,
    Professional,
    Playful,
    Editorial,
}

/// Generation settings — controls the output.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct GenSettings {
    pub scope: GenScope,
    pub length: GenLength,
    pub style: GenStyle,
}
