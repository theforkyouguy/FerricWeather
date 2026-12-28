#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main(){win::run();}
#[cfg(not(windows))]
fn main(){println!("FerricWeather is a native Windows application. Run cargo test for portable core tests.");}
