use std::{env, process::Command};

// An explicit device lets FFmpeg initialize a software Vulkan implementation
// on headless hosts where libplacebo's automatic device selection skips it.
pub fn configure(cmd: &mut Command) {
    if let Some(device) = env::var_os("LAYOUT_VULKAN_DEVICE") {
        let index = device
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
            .expect("LAYOUT_VULKAN_DEVICE must be a device index");
        cmd.arg("-init_hw_device")
            .arg(format!("vulkan=gpu:{index}"))
            .args(["-filter_hw_device", "gpu"]);
    }
}
