//! Shared building blocks for the launcher, applications, and soundbank tools.
//!
//! The `boot` feature enables partition selection, `soundbank` enables the
//! serialized soundbank layout, `welcome` enables display helpers, and
//! `launcher-icons` enables drawing launcher metadata icons.
//! Other modules are available without features.

#![no_std]

extern crate alloc;

#[cfg(test)]
extern crate std;

pub mod app_image;
pub mod app_metadata;
pub mod board;
#[cfg(feature = "boot")]
pub mod boot_selection;
pub mod encoder_navigation;
pub mod progress_bar;
#[cfg(feature = "soundbank")]
pub mod soundbank_layout;
#[cfg(feature = "welcome")]
pub mod welcome;
