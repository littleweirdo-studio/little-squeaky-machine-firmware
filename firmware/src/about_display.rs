use alloc::{format, string::String};

pub(crate) fn about_text(mac: &[u8; 6], version: &str) -> String {
    format!(
        "ID:{:02X}{:02X}{:02X}{:02X}{:02X}{:02X} Little SQυεΛκY Machine v{} ♫ §QυεΛΛΛΛκκ ħαρρεηs! ♥♪LittleWeirdo♪♥",
        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5], version
    )
}

#[cfg(test)]
#[path = "../tests/unit/about_display_tests.rs"]
mod tests;
