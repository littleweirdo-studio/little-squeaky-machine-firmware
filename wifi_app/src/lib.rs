#![cfg_attr(not(test), no_std)]
#![cfg(test)]

extern crate alloc;

use lsm_app_common::soundbank_layout;

mod credentials;
mod http;
mod image;
mod key_input;
mod patch_upload;
mod soundbank;
mod upload;
