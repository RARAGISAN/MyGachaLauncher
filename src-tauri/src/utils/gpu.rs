#[cfg(target_os = "linux")]
pub fn apply_nvidia_workarounds() {
    use wgpu::{BackendOptions, Backends, DeviceType, GlBackendOptions, Instance, InstanceDescriptor, InstanceFlags, };

    let instance = Instance::new(&InstanceDescriptor {
        flags: InstanceFlags::empty(),
        backends: Backends::GL | Backends::VULKAN,
        memory_budget_thresholds: Default::default(),
        backend_options: BackendOptions {
            gl: GlBackendOptions::default(),
            dx12: Default::default(),
            noop: Default::default(),
        },
    });

    let has_nvidia = instance.enumerate_adapters(Backends::all()).iter().map(|adapter| adapter.get_info()).any(|info| {
        matches!(info.device_type, DeviceType::DiscreteGpu | DeviceType::IntegratedGpu | DeviceType::VirtualGpu) && info.name.to_ascii_lowercase().contains("nvidia")
    });
    if !has_nvidia { return; }

    let is_set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let is_wayland = is_set("WAYLAND_DISPLAY") && std::env::var("GDK_BACKEND").map_or(true, |backend| !backend.starts_with("x11"));
    for (name, value) in nvidia_env(is_wayland, is_set("HYPRLAND_INSTANCE_SIGNATURE")) {
        // Whatever the user set by hand wins
        if std::env::var_os(name).is_none() { unsafe { std::env::set_var(name, value); } }
    }
}

/// WebKitGTK settings that avoid its NVIDIA crashes while keeping the interface drawn by the GPU.
/// Never set WEBKIT_DISABLE_COMPOSITING_MODE here: it moves all drawing to the CPU and makes the launcher stutter.
/// See https://v2.tauri.app/develop/debug/linux-graphics/
#[cfg(target_os = "linux")]
fn nvidia_env(is_wayland: bool, is_hyprland: bool) -> Vec<(&'static str, &'static str)> {
    // X11 shows a blank window with the DMABUF renderer, and Hyprland closes the connection
    if !is_wayland || is_hyprland { return vec![("WEBKIT_DISABLE_DMABUF_RENDERER", "1"), ("__GL_THREADED_OPTIMIZATIONS", "0"), ("__NV_DISABLE_EXPLICIT_SYNC", "1")]; }
    vec![("__NV_DISABLE_EXPLICIT_SYNC", "1")]
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::nvidia_env;

    #[test]
    fn never_moves_drawing_to_the_cpu() {
        for (is_wayland, is_hyprland) in [(true, false), (true, true), (false, false)] {
            assert!(nvidia_env(is_wayland, is_hyprland).iter().all(|(name, _)| *name != "WEBKIT_DISABLE_COMPOSITING_MODE"));
        }
    }

    #[test]
    fn dmabuf_stays_on_for_wayland_except_hyprland() {
        let disables_dmabuf = |is_wayland, is_hyprland| nvidia_env(is_wayland, is_hyprland).iter().any(|(name, _)| *name == "WEBKIT_DISABLE_DMABUF_RENDERER");
        assert!(!disables_dmabuf(true, false));
        assert!(disables_dmabuf(true, true));
        assert!(disables_dmabuf(false, false));
    }
}
