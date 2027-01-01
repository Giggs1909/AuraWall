//! Step 3 GPU live-wallpaper engine: wgpu (DX12) rendering onto a Win32 window
//! parented behind the desktop icons (WorkerW / Progman trick), with static
//! wallpaper fallback via SystemParametersInfoW.

use serde_json::{json, Value};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::future::Future;
use std::num::NonZeroIsize;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use wgpu::rwh::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};

pub type Reply = SyncSender<Result<Value, String>>;

// ---------------------------------------------------------------------------
// Win32 FFI (raw externs, no `windows` crate)
// ---------------------------------------------------------------------------

pub(crate) type HWND = isize;
type HINSTANCE = isize;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct SYSTEMTIME {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: usize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: isize,
}

#[allow(non_snake_case)]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        hwnd_parent: HWND,
        h_menu: isize,
        h_instance: HINSTANCE,
        lp_param: *const c_void,
    ) -> HWND;
    fn DestroyWindow(hwnd: HWND) -> i32;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn SetWindowPos(
        hwnd: HWND,
        insert_after: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn GetWindow(hwnd: HWND, cmd: u32) -> HWND;
    fn FindWindowExW(
        parent: HWND,
        child_after: HWND,
        class_name: *const u16,
        window_name: *const u16,
    ) -> HWND;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    fn SendMessageTimeoutW(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        flags: u32,
        timeout: u32,
        result: *mut usize,
    ) -> LRESULT;
    fn GetParent(hwnd: HWND) -> HWND;
    fn IsWindow(hwnd: HWND) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn SetLayeredWindowAttributes(hwnd: HWND, key: u32, alpha: u8, flags: u32) -> i32;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetCursorPos(point: *mut POINT) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn GetLocalTime(st: *mut SYSTEMTIME);
    fn SystemParametersInfoW(action: u32, param: u32, pv_param: *mut c_void, win_ini: u32) -> i32;
    fn LoadCursorW(hinstance: HINSTANCE, name: *const u16) -> isize;
}

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_EX_NOREDIRECTIONBITMAP: u32 = 0x0020_0000;
const GWL_EXSTYLE: i32 = -20;
const GW_HWNDNEXT: u32 = 2;
const LWA_ALPHA: u32 = 2;
const HWND_TOP: HWND = 0;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_NCHITTEST: u32 = 0x0084;
const HTTRANSPARENT: isize = -1;
const SPI_SETDESKWALLPAPER: u32 = 20;
const SPIF_UPDATEINIFILE: u32 = 1;
const SPIF_SENDCHANGE: u32 = 2;
const VK_LBUTTON: i32 = 0x01;
const ATTACH_RETRY: Duration = Duration::from_millis(250);
const CHECK_INTERVAL: Duration = Duration::from_millis(250);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const FALLBACK_DEADLINE: Duration = Duration::from_millis(1500);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn find_window_ex(parent: HWND, after: HWND, class: &str, title: Option<&str>) -> HWND {
    let c = wide(class);
    let t = title.map(wide);
    FindWindowExW(
        parent,
        after,
        c.as_ptr(),
        t.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
    )
}

unsafe fn find_window(class: &str, title: Option<&str>) -> HWND {
    let c = wide(class);
    let t = title.map(wide);
    FindWindowW(
        c.as_ptr(),
        t.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
    )
}

pub(crate) fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// True if `hwnd` sits below `top` in the z-order (top's GW_HWNDNEXT chain reaches it).
unsafe fn is_below(hwnd: HWND, top: HWND) -> bool {
    let mut w = GetWindow(top, GW_HWNDNEXT);
    let mut guard = 0;
    while w != 0 && guard < 1024 {
        if w == hwnd {
            return true;
        }
        w = GetWindow(w, GW_HWNDNEXT);
        guard += 1;
    }
    false
}

/// Win11 24H2+ (raised desktop): Progman owns SHELLDLL_DefView and is NOREDIRECTIONBITMAP.
unsafe fn is_raised_desktop(progman: HWND) -> bool {
    let ex = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32;
    ex & WS_EX_NOREDIRECTIONBITMAP != 0
        || find_window_ex(progman, 0, "SHELLDLL_DefView", None) != 0
}

/// Raised desktop: a visible child WorkerW of Progman that sits below SHELLDLL_DefView.
unsafe fn find_raised_workerw(progman: HWND) -> Option<HWND> {
    let (sw, sh) = screen_size();
    let defview = find_window_ex(progman, 0, "SHELLDLL_DefView", None);
    let mut w = 0 as HWND;
    loop {
        w = find_window_ex(progman, w, "WorkerW", None);
        if w == 0 {
            break;
        }
        if IsWindowVisible(w) == 0 {
            continue;
        }
        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(w, &mut rc) == 0 {
            continue;
        }
        if rc.right - rc.left < sw / 2 || rc.bottom - rc.top < sh / 2 {
            continue;
        }
        if defview != 0 && !is_below(w, defview) {
            continue;
        }
        return Some(w);
    }
    None
}

/// Find the window that should host our render window.
/// Returns (host_hwnd, layered_child): layered_child is true when the host is Progman
/// itself and our window must be a WS_EX_LAYERED child placed right below SHELLDLL_DefView.
pub(crate) unsafe fn discover_host() -> Option<(HWND, bool)> {
    let progman = find_window("Progman", None);
    if progman == 0 {
        return None;
    }
    if is_raised_desktop(progman) {
        // Ask Progman to spawn the wallpaper WorkerW (observed needed on Win11 24H2+).
        SendMessageTimeoutW(progman, 0x052C, 0xD, 1, 0, 500, std::ptr::null_mut());
        SendMessageTimeoutW(progman, 0x052C, 0xD, 1, 0, 500, std::ptr::null_mut());
        if let Some(w) = find_raised_workerw(progman) {
            return Some((w, false));
        }
        return Some((progman, true));
    }
    // Classic Windows 10 path: 0x052C (0,0) makes Progman spawn the top-level WorkerW
    // that sits behind the WorkerW which hosts SHELLDLL_DefView.
    SendMessageTimeoutW(progman, 0x052C, 0, 0, 0, 500, std::ptr::null_mut());
    let mut w = 0 as HWND;
    loop {
        w = find_window_ex(0, w, "WorkerW", None);
        if w == 0 {
            break;
        }
        if find_window_ex(w, 0, "SHELLDLL_DefView", None) != 0 {
            let host = find_window_ex(0, w, "WorkerW", None);
            if host != 0 && IsWindowVisible(host) != 0 {
                return Some((host, false));
            }
        }
    }
    if let Some(w) = find_raised_workerw(progman) {
        return Some((w, false));
    }
    None
}

static CLASS_ONCE: std::sync::Once = std::sync::Once::new();

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT,
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn ensure_window_class() {
    CLASS_ONCE.call_once(|| unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = wide("AuraWallHost");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: wnd_proc as *const () as usize,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: LoadCursorW(0, 32512 as *const u16),
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);
    });
}

/// Zero-sized Windows display handle (raw-window-handle's `DisplayHandle` isn't Sync).
#[derive(Debug)]
struct WinDisplay;

impl wgpu::rwh::HasDisplayHandle for WinDisplay {
    fn display_handle(&self) -> Result<wgpu::rwh::DisplayHandle<'_>, HandleError> {
        // SAFETY: WindowsDisplayHandle carries no borrowed data.
        Ok(unsafe {
            wgpu::rwh::DisplayHandle::borrow_raw(wgpu::rwh::RawDisplayHandle::Windows(
                wgpu::rwh::WindowsDisplayHandle::new(),
            ))
        })
    }
}

struct RawHwnd(isize);

impl HasWindowHandle for RawHwnd {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let nz = NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        let handle: RawWindowHandle = Win32WindowHandle::new(nz).into();
        // SAFETY: the HWND outlives the surface (WindowGuard is dropped after the surface).
        Ok(unsafe { WindowHandle::borrow_raw(handle) })
    }
}

struct WindowGuard(HWND);

impl Drop for WindowGuard {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

struct Live {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    hwnd: HWND,
    host: HWND,
    layered: bool,
    // Declared last so the surface is dropped before the HWND is destroyed.
    _win: WindowGuard,
}

fn create_live(instance: &wgpu::Instance, adapter: &wgpu::Adapter, device: &wgpu::Device, host: HWND, layered: bool) -> Result<Live, String> {
    let (sw, sh) = screen_size();
    if sw <= 0 || sh <= 0 {
        return Err("no primary monitor".into());
    }
    ensure_window_class();
    unsafe {
        let cls = wide("AuraWallHost");
        let title = wide("AuraWall");
        let mut ex = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT;
        if layered {
            ex |= WS_EX_LAYERED;
        }
        let style = WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS;
        let hwnd = CreateWindowExW(
            ex,
            cls.as_ptr(),
            title.as_ptr(),
            style,
            0,
            0,
            sw,
            sh,
            host,
            0,
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null(),
        );
        if hwnd == 0 {
            return Err(format!("CreateWindowExW failed ({})", std::io::Error::last_os_error()));
        }
        let guard = WindowGuard(hwnd);
        if layered {
            let defview = find_window_ex(host, 0, "SHELLDLL_DefView", None);
            // Layered children are invisible until an alpha is set.
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
            let after = if defview != 0 { defview } else { HWND_TOP };
            SetWindowPos(hwnd, after, 0, 0, sw, sh, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        } else {
            SetWindowPos(hwnd, HWND_TOP, 0, 0, sw, sh, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }

        let surface = instance
            .create_surface(wgpu::SurfaceTarget::from_window_without_display(RawHwnd(hwnd)))
            .map_err(|e| format!("create_surface failed: {e}"))?;
        let caps = surface.get_capabilities(adapter);
        let mut config = surface
            .get_default_config(adapter, sw as u32, sh as u32)
            .ok_or_else(|| "surface unsupported by adapter".to_string())?;
        // Prefer the non-sRGB BGRA format so offscreen readback bytes are BMP-ready.
        if caps.formats.contains(&wgpu::TextureFormat::Bgra8Unorm) {
            config.format = wgpu::TextureFormat::Bgra8Unorm;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 2;
        surface.configure(device, &config);
        Ok(Live {
            surface,
            config,
            hwnd,
            host,
            layered,
            _win: guard,
        })
    }
}

fn live_valid(live: &Live) -> bool {
    let (sw, sh) = screen_size();
    if sw as u32 != live.config.width || sh as u32 != live.config.height {
        return false;
    }
    unsafe {
        if IsWindow(live.hwnd) == 0 || IsWindow(live.host) == 0 {
            return false;
        }
        if GetParent(live.hwnd) != live.host || IsWindowVisible(live.hwnd) == 0 {
            return false;
        }
        if live.layered {
            let defview = find_window_ex(live.host, 0, "SHELLDLL_DefView", None);
            if defview == 0 || !is_below(live.hwnd, defview) {
                return false;
            }
        } else if IsWindowVisible(live.host) == 0 {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// wgpu device, pipelines and shader upload
// ---------------------------------------------------------------------------

const UNIFORM_BYTES: u64 = 80; // 20 x f32, matches AuraUniforms in every WGSL file
const CLICK_BYTES: u64 = 80; // 5 x vec4f

struct ThreadWaker(std::thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

fn waker() -> Waker {
    Waker::from(Arc::new(ThreadWaker(std::thread::current())))
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let waker = waker();
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

/// Drive a device-dependent future (error scopes, compilation info) by polling the device.
fn block_on_poll<F: Future>(device: &wgpu::Device, fut: F) -> Option<F::Output> {
    let waker = waker();
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    for _ in 0..5000 {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return Some(v);
        }
        let _ = device.poll(wgpu::PollType::Poll);
        std::thread::sleep(Duration::from_millis(1));
    }
    None
}

fn f32_bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding/invalid bit patterns and the slice stays alive for the call.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

struct Gpu {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::PipelineLayout,
    uniform_buf: wgpu::Buffer,
    clicks_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl Gpu {
    fn new() -> Result<Gpu, String> {
        // wgpu 31 requires a display handle on the instance before create_surface() accepts raw HWNDs.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(WinDisplay),
        ));
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("no GPU adapter: {e}"))?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("aurawall"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| format!("request_device failed: {e}"))?;

        let mut entries = Vec::new();
        for binding in [0u32, 1u32] {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            });
        }
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("aura-bgl"),
            entries: &entries,
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("aura-layout"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("aura-uniforms"),
            size: UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let clicks_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("aura-clicks"),
            size: CLICK_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("aura-bind-group"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: clicks_buf.as_entire_binding(),
                },
            ],
        });
        Ok(Gpu {
            instance,
            adapter,
            device,
            queue,
            layout,
            uniform_buf,
            clicks_buf,
            bind_group,
        })
    }
}

fn create_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Compile `source`; on any WGSL/pipeline error log the cause and fall back to FALLBACK_WGSL.
/// Returns (pipeline, used_builtin_fallback).
fn build_pipeline(gpu: &Gpu, format: wgpu::TextureFormat, source: &str, label: &str) -> (wgpu::RenderPipeline, bool) {
    let device = &gpu.device;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let info = block_on_poll(device, module.get_compilation_info()).unwrap_or_default();
    let has_error = info
        .messages
        .iter()
        .any(|m| matches!(m.message_type, wgpu::CompilationMessageType::Error));
    let mut pipeline = None;
    if !has_error {
        pipeline = Some(create_pipeline(device, &gpu.layout, &module, format, label));
    }
    drop(module);
    let scope_err = block_on_poll(device, scope.pop()).flatten();
    if !has_error && scope_err.is_none() {
        if let Some(p) = pipeline {
            return (p, false);
        }
    }
    for m in &info.messages {
        eprintln!("aurawall: shader '{label}' {:?}: {}", m.message_type, m.message);
    }
    if let Some(e) = scope_err {
        eprintln!("aurawall: shader '{label}' pipeline error: {e}");
    }
    let fallback = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("aurawall-fallback"),
        source: wgpu::ShaderSource::Wgsl(crate::engine::shader::FALLBACK_WGSL.into()),
    });
    let fb = create_pipeline(device, &gpu.layout, &fallback, format, "aurawall-fallback");
    (fb, true)
}

fn draw_scene(encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, pipeline: &wgpu::RenderPipeline, bind_group: &wgpu::BindGroup) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("aura-pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[]);
    pass.draw(0..3, 0..1);
}

// ---------------------------------------------------------------------------
// Static fallback: render offscreen -> 24-bit BMP -> SystemParametersInfoW
// ---------------------------------------------------------------------------

fn encode_bmp_24(w: u32, h: u32, padded: u32, data: &[u8], format: wgpu::TextureFormat) -> Vec<u8> {
    let row_bytes = (w * 3 + 3) & !3;
    let pixel_size = row_bytes * h;
    let file_size = 54 + pixel_size;
    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes()); // positive height = bottom-up rows
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&pixel_size.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    let swap_rb = matches!(
        format,
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
    );
    for y in (0..h).rev() {
        let row_start = (y * padded) as usize;
        let mut written = 0u32;
        for x in 0..w {
            let i = row_start + (x * 4) as usize;
            if swap_rb {
                out.push(data[i + 2]);
                out.push(data[i + 1]);
                out.push(data[i]);
            } else {
                out.push(data[i]);
                out.push(data[i + 1]);
                out.push(data[i + 2]);
            }
            written += 3;
        }
        while written < row_bytes {
            out.push(0);
            written += 1;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Engine state + loop
// ---------------------------------------------------------------------------

struct Active {
    id: String,
    source: String,
    pipeline: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
}

struct Pending {
    reply: Reply,
    shader: String,
    deadline: Instant,
}

struct Engine {
    gpu: Option<Gpu>,
    live: Option<Live>,
    active: Option<Active>,
    paused: bool,
    needs_frame: bool,
    pending: Option<Pending>,
    start: Instant,
    last_frame: Instant,
    last_attach_try: Instant,
    last_validate: Instant,
    attach_attempts: u32,
    cursor_prev: (f32, f32),
    cursor: (f32, f32),
    cursor_speed: f32,
    mouse_down: bool,
    clicks: VecDeque<[f32; 3]>,
    last_click: (f32, f32),
    last_click_time: f32,
    flip_from: f32,
    flip_to: f32,
    flip_start: Option<f32>,
    flip_angle: f32,
    sand_top: f32,
}

impl Engine {
    fn new() -> Engine {
        let now = Instant::now();
        Engine {
            gpu: None,
            live: None,
            active: None,
            paused: false,
            needs_frame: false,
            pending: None,
            start: now,
            last_frame: now,
            last_attach_try: now - Duration::from_secs(1),
            last_validate: now,
            attach_attempts: 0,
            cursor_prev: (0.5, 0.5),
            cursor: (0.5, 0.5),
            cursor_speed: 0.0,
            mouse_down: false,
            clicks: VecDeque::new(),
            last_click: (0.5, 0.5),
            last_click_time: -1000.0,
            flip_from: 0.0,
            flip_to: 0.0,
            flip_start: None,
            flip_angle: 0.0,
            sand_top: 0.75,
        }
    }

    fn ensure_gpu(&mut self) -> Result<(), String> {
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::new()?);
        }
        Ok(())
    }

    fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Apply { id, reply } => self.handle_apply(id, reply),
            Cmd::Pause { reply } => {
                self.paused = true;
                let _ = reply.send(Ok(json!({"paused": true})));
            }
            Cmd::Resume { reply } => {
                self.paused = false;
                self.needs_frame = true;
                let _ = reply.send(Ok(json!({"paused": false})));
            }
            Cmd::Stop { reply } => {
                if let Some(p) = self.pending.take() {
                    let _ = p.reply.send(Err("superseded by a media wallpaper".into()));
                }
                // Dropping `live` destroys the render window so the hosted media
                // webview can take its place behind the desktop icons.
                self.live = None;
                self.active = None;
                self.paused = false;
                self.needs_frame = false;
                self.attach_attempts = 0;
                let _ = reply.send(Ok(json!({"stopped": true})));
            }
        }
    }

    fn handle_apply(&mut self, id: String, reply: Reply) {
        if let Err(e) = self.ensure_gpu() {
            eprintln!("aurawall: GPU init failed: {e}");
            let _ = reply.send(Err(e));
            return;
        }
        let Some(def) = crate::engine::shader::find(&id) else {
            let _ = reply.send(Err(format!("unknown wallpaper: {id}")));
            return;
        };
        if let Some(old) = self.pending.take() {
            let _ = old.reply.send(Err("superseded by a newer apply_wallpaper call".into()));
        }
        let format = self.live.as_ref().map_or(wgpu::TextureFormat::Bgra8Unorm, |l| l.config.format);
        let (pipeline, used_fallback) = {
            let gpu = self.gpu.as_ref().expect("gpu ensured above");
            build_pipeline(gpu, format, def.source, def.id)
        };
        if used_fallback {
            eprintln!("aurawall: shader '{}' failed to compile; running built-in fallback shader instead", def.id);
        }
        let switching_to_pasir = def.id == "pasir" && self.active.as_ref().map_or(true, |a| a.id != "pasir");
        if switching_to_pasir {
            self.flip_angle = 0.0;
            self.sand_top = 0.75;
            self.flip_start = None;
            self.flip_from = 0.0;
            self.flip_to = 0.0;
        }
        self.active = Some(Active {
            id: def.id.to_string(),
            source: def.source.to_string(),
            pipeline,
            format,
        });
        self.needs_frame = true;
        self.last_attach_try = Instant::now() - ATTACH_RETRY;
        self.pending = Some(Pending {
            reply,
            shader: def.id.to_string(),
            deadline: Instant::now() + FALLBACK_DEADLINE,
        });
        self.tick();
    }

    fn rebuild_pipeline(&mut self, format: wgpu::TextureFormat) {
        let (Some(gpu), Some(active)) = (self.gpu.as_ref(), self.active.as_mut()) else {
            return;
        };
        let label = active.id.clone();
        let source = active.source.clone();
        let (pipeline, used_fallback) = build_pipeline(gpu, format, &source, &label);
        if used_fallback {
            eprintln!("aurawall: shader '{label}' failed to compile for the surface format; using built-in fallback shader");
        }
        active.pipeline = pipeline;
        active.format = format;
    }

    fn log_attach_failure(&mut self, msg: &str) {
        if self.attach_attempts <= 2 || self.attach_attempts % 40 == 0 {
            eprintln!("aurawall: attach attempt {}: {msg}", self.attach_attempts);
        }
    }

    fn try_attach(&mut self, now: Instant) {
        self.last_attach_try = now;
        self.attach_attempts = self.attach_attempts.saturating_add(1);
        let Some((host_hwnd, layered)) = (unsafe { discover_host() }) else {
            self.log_attach_failure("desktop host window not found");
            return;
        };
        let res = match self.gpu.as_ref() {
            Some(gpu) => create_live(&gpu.instance, &gpu.adapter, &gpu.device, host_hwnd, layered),
            None => return,
        };
        match res {
            Ok(live) => {
                let fmt = live.config.format;
                if self.active.as_ref().map_or(false, |a| a.format != fmt) {
                    self.rebuild_pipeline(fmt);
                }
                self.live = Some(live);
                self.last_validate = now;
                self.needs_frame = true;
                self.attach_attempts = 0;
            }
            Err(e) => self.log_attach_failure(&e),
        }
    }

    fn current_flip_angle(&self, t: f32) -> f32 {
        match self.flip_start {
            Some(start) => {
                let p = ((t - start) / 1.2).clamp(0.0, 1.0);
                let e = p * p * (3.0 - 2.0 * p);
                self.flip_from + (self.flip_to - self.flip_from) * e
            }
            None => self.flip_angle,
        }
    }

    /// Sample cursor/click/hour/ambient state and upload the uniform + click-history buffers.
    fn prepare_frame(&mut self, now: Instant) -> Result<(), String> {
        let dt = now.duration_since(self.last_frame).as_secs_f32().clamp(0.0, 0.25);
        self.last_frame = now;
        let t = now.duration_since(self.start).as_secs_f64() as f32;
        let (sw, sh) = screen_size();
        let swf = sw.max(1) as f32;
        let shf = sh.max(1) as f32;

        let mut pt = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } != 0 {
            self.cursor = (
                (pt.x as f32 / swf).clamp(0.0, 1.0),
                (pt.y as f32 / shf).clamp(0.0, 1.0),
            );
        }
        let dx = self.cursor.0 - self.cursor_prev.0;
        let dy = self.cursor.1 - self.cursor_prev.1;
        let raw_speed = ((dx * dx + dy * dy).sqrt() / dt.max(1.0 / 240.0)).clamp(0.0, 4.0);
        self.cursor_speed = self.cursor_speed * 0.82 + raw_speed * 0.18;
        self.cursor_prev = self.cursor;

        let down = (unsafe { GetAsyncKeyState(VK_LBUTTON) } as u16 & 0x8000) != 0;
        if down && !self.mouse_down {
            self.last_click = self.cursor;
            self.last_click_time = t;
            if self.clicks.len() >= 5 {
                self.clicks.pop_front();
            }
            self.clicks.push_back([self.cursor.0, self.cursor.1, t]);
            if self.active.as_ref().map_or(false, |a| a.id == "pasir") {
                // Flip another 180 degrees from wherever the hourglass currently is.
                let cur = self.current_flip_angle(t);
                self.flip_from = cur;
                self.flip_to = cur + std::f32::consts::PI;
                self.flip_start = Some(t);
            }
        }
        self.mouse_down = down;

        if let Some(start) = self.flip_start {
            let p = ((t - start) / 1.2).clamp(0.0, 1.0);
            let e = p * p * (3.0 - 2.0 * p);
            self.flip_angle = self.flip_from + (self.flip_to - self.flip_from) * e;
            if p >= 1.0 {
                self.flip_start = None;
                // After the 180° turn, the old bottom bulb becomes the new top.
                self.sand_top = (1.0 - self.sand_top).clamp(0.0, 1.0);
            }
        }
        if self.flip_start.is_none() {
            self.sand_top = (self.sand_top - dt / 14.0).clamp(0.0, 1.0);
        }

        let mut st = SYSTEMTIME {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        let hour = st.hour as f32 + st.minute as f32 / 60.0 + st.second as f32 / 3600.0;

        // Ambient parameters: no UI sliders are wired yet, so the engine animates them gently.
        let precipitation = 0.55 + 0.25 * (t * 0.07).sin();
        let energy = 0.55 + 0.30 * (t * 0.8).sin() + 0.08 * (t * 2.3).sin();
        let scroll = 0.5 - 0.5 * (t * 0.35).cos();

        let (rw, rh) = self
            .live
            .as_ref()
            .map_or((sw.max(1) as u32, sh.max(1) as u32), |l| (l.config.width, l.config.height));
        let uniforms: [f32; 20] = [
            t,
            precipitation,
            energy,
            scroll,
            hour,
            self.last_click_time,
            0.0,
            0.0,
            rw as f32,
            rh as f32,
            self.cursor.0,
            self.cursor.1,
            self.last_click.0,
            self.last_click.1,
            self.cursor_speed,
            self.flip_angle,
            self.sand_top,
            0.0,
            0.0,
            0.0,
        ];
        let mut click_data = [0.0f32; 20];
        for (i, c) in self.clicks.iter().enumerate().take(5) {
            click_data[i * 4] = c[0];
            click_data[i * 4 + 1] = c[1];
            click_data[i * 4 + 2] = c[2];
            click_data[i * 4 + 3] = 1.0;
        }
        let gpu = self.gpu.as_ref().ok_or("gpu not initialized")?;
        gpu.queue.write_buffer(&gpu.uniform_buf, 0, f32_bytes(&uniforms));
        gpu.queue.write_buffer(&gpu.clicks_buf, 0, f32_bytes(&click_data));
        Ok(())
    }

    fn render_frame(&mut self, now: Instant) -> Present {
        if let Err(e) = self.prepare_frame(now) {
            eprintln!("aurawall: prepare_frame failed: {e}");
            return Present::Retry;
        }
        let (Some(gpu), Some(live), Some(active)) = (self.gpu.as_ref(), self.live.as_ref(), self.active.as_ref()) else {
            return Present::Retry;
        };
        let frame = match live.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => return Present::Retry,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => return Present::Reconfigure,
            wgpu::CurrentSurfaceTexture::Validation => {
                eprintln!("aurawall: surface validation error; re-attaching");
                return Present::Reconfigure;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("aura-frame") });
        draw_scene(&mut enc, &view, &active.pipeline, &gpu.bind_group);
        gpu.queue.submit(Some(enc.finish()));
        gpu.queue.present(frame);
        Present::Ok
    }

    fn apply_static_fallback(&mut self, now: Instant) -> Result<(), String> {
        self.prepare_frame(now)?;
        let gpu = self.gpu.as_ref().ok_or("gpu not initialized")?;
        let active = self.active.as_ref().ok_or("no active wallpaper")?;
        let (sw, sh) = screen_size();
        let (w, h) = (sw.max(1) as u32, sh.max(1) as u32);
        let format = active.format;
        let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("aura-static"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded = (w * 4 + align - 1) / align * align;
        let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("aura-static-readback"),
            size: padded as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("aura-static-enc") });
        draw_scene(&mut enc, &view, &active.pipeline, &gpu.bind_group);
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit(Some(enc.finish()));

        let (tx, rx) = mpsc::channel();
        readback.slice(..).map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv_timeout(Duration::from_secs(5))
            .map_err(|e| format!("readback timeout: {e}"))?
            .map_err(|e| format!("readback map failed: {e}"))?;
        let data = readback
            .slice(..)
            .get_mapped_range()
            .map_err(|e| format!("mapped range: {e}"))?;
        let bmp = encode_bmp_24(w, h, padded, &data, format);
        drop(data);
        readback.unmap();

        let path = crate::config::cache_dir().join("aurawall-fallback.bmp");
        std::fs::write(&path, &bmp).map_err(|e| format!("write bmp: {e}"))?;
        let wpath = wide(&path.to_string_lossy());
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                wpath.as_ptr() as *mut c_void,
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        };
        if ok == 0 {
            return Err(format!(
                "SystemParametersInfoW failed ({})",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if self.active.is_none() {
            return;
        }
        // Re-check the desktop host every 250ms (Explorer restarts, z-order changes, resolution changes).
        if self.live.is_some() && now.duration_since(self.last_validate) >= CHECK_INTERVAL {
            self.last_validate = now;
            let valid = self.live.as_ref().map_or(false, live_valid);
            if !valid {
                eprintln!("aurawall: desktop host changed; re-attaching");
                self.live = None;
                self.last_attach_try = now - ATTACH_RETRY;
            }
        }
        if self.live.is_none() && self.gpu.is_some() && now.duration_since(self.last_attach_try) >= ATTACH_RETRY {
            self.try_attach(now);
        }
        if let Some(p) = self.pending.as_ref() {
            if self.live.is_none() && now >= p.deadline {
                let p = self.pending.take().expect("pending checked above");
                match self.apply_static_fallback(now) {
                    Ok(()) => {
                        eprintln!("aurawall: live desktop attach unavailable; static wallpaper fallback applied");
                        let _ = p.reply.send(Ok(json!({"status": "static", "shader": p.shader})));
                    }
                    Err(e) => {
                        eprintln!("aurawall: static fallback failed: {e}");
                        let _ = p.reply.send(Err(format!("live attach failed and static fallback failed: {e}")));
                    }
                }
            }
        }
        if self.live.is_some() && (!self.paused || self.needs_frame || self.pending.is_some()) {
            match self.render_frame(now) {
                Present::Ok => {
                    self.needs_frame = false;
                    if let Some(p) = self.pending.take() {
                        let _ = p.reply.send(Ok(json!({"status": "live", "shader": p.shader})));
                    }
                }
                Present::Retry => {}
                Present::Reconfigure => {
                    eprintln!("aurawall: surface lost or outdated; re-attaching");
                    self.live = None;
                    self.last_attach_try = now - ATTACH_RETRY;
                }
            }
        }
    }
}

enum Present {
    Ok,
    Retry,
    Reconfigure,
}

enum Cmd {
    Apply { id: String, reply: Reply },
    Pause { reply: Reply },
    Resume { reply: Reply },
    Stop { reply: Reply },
}

// ---------------------------------------------------------------------------
// Public API (called from Tauri commands on the main thread)
// ---------------------------------------------------------------------------

static ENGINE: OnceLock<Mutex<Option<SyncSender<Cmd>>>> = OnceLock::new();

fn engine_sender() -> Result<SyncSender<Cmd>, String> {
    let lock = ENGINE.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().map_err(|_| "engine mutex poisoned".to_string())?;
    if let Some(tx) = guard.as_ref() {
        return Ok(tx.clone());
    }
    let (tx, rx) = mpsc::sync_channel::<Cmd>(64);
    std::thread::Builder::new()
        .name("aura-engine".into())
        .spawn(move || engine_thread(rx))
        .map_err(|e| format!("spawn engine thread: {e}"))?;
    *guard = Some(tx.clone());
    Ok(tx)
}

fn engine_thread(rx: Receiver<Cmd>) {
    let mut engine = Engine::new();
    loop {
        let timeout = if engine.active.is_some() && (!engine.paused || engine.needs_frame || engine.pending.is_some()) {
            FRAME_INTERVAL
        } else {
            Duration::from_millis(100)
        };
        match rx.recv_timeout(timeout) {
            Ok(cmd) => engine.handle(cmd),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        engine.tick();
    }
}

fn call(make: impl Fn(Reply) -> Cmd) -> Result<Value, String> {
    let lock = ENGINE.get_or_init(|| Mutex::new(None));
    let mut last_err = String::new();
    for _ in 0..2 {
        let sender = engine_sender()?;
        let (tx, rx) = mpsc::sync_channel::<Result<Value, String>>(1);
        match sender.send(make(tx)) {
            Ok(()) => {
                return rx
                    .recv_timeout(Duration::from_secs(12))
                    .map_err(|_| "engine did not respond in time".to_string())?;
            }
            Err(_) => {
                // The engine thread is gone; drop the cached sender so the next round spawns a new one.
                if let Ok(mut guard) = lock.lock() {
                    *guard = None;
                }
                last_err = "engine thread unavailable".into();
            }
        }
    }
    Err(last_err)
}

pub fn apply(id: &str) -> Result<Value, String> {
    call(|reply| Cmd::Apply {
        id: id.to_string(),
        reply,
    })
}

pub fn pause() -> Result<Value, String> {
    call(|reply| Cmd::Pause { reply })
}

pub fn resume() -> Result<Value, String> {
    call(|reply| Cmd::Resume { reply })
}

/// Tear down the wgpu render window (used when a hosted media wallpaper takes over).
pub fn stop() -> Result<Value, String> {
    call(|reply| Cmd::Stop { reply })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmp_encoder_is_bottom_up_24bit() {
        // 2x2 BGRA texture; padded row = 256 bytes (COPY_BYTES_PER_ROW_ALIGNMENT).
        let padded = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let mut data = vec![0u8; (padded * 2) as usize];
        // top row (y=0): pixel0 = A1, pixel1 = B1 ; bottom row (y=1): pixel0 = C1, pixel1 = D1
        data[0..4].copy_from_slice(&[10, 20, 30, 255]);
        data[4..8].copy_from_slice(&[40, 50, 60, 255]);
        let row1 = padded as usize;
        data[row1..row1 + 4].copy_from_slice(&[70, 80, 90, 255]);
        data[row1 + 4..row1 + 8].copy_from_slice(&[100, 110, 120, 255]);
        let bmp = encode_bmp_24(2, 2, padded, &data, wgpu::TextureFormat::Bgra8Unorm);
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bmp[2..6].try_into().unwrap()) as usize, bmp.len());
        assert_eq!(u16::from_le_bytes(bmp[28..30].try_into().unwrap()), 24);
        // row_bytes for width 2 = 6 -> padded to 8 bytes per row (4-byte aligned)
        assert_eq!(bmp.len(), 54 + 8 * 2);
        // first stored row is the bottom row (y=1): pixel0 = (B=70,G=80,R=90)
        assert_eq!(&bmp[54..57], &[70, 80, 90]);
        assert_eq!(&bmp[57..60], &[100, 110, 120]);
        assert_eq!(&bmp[60..62], &[0, 0]);
        // second stored row is the top row (y=0)
        assert_eq!(&bmp[62..65], &[10, 20, 30]);
        assert_eq!(&bmp[65..68], &[40, 50, 60]);
        // RGBA input swaps R and B
        let rgba = encode_bmp_24(2, 2, padded, &data, wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(&rgba[54..57], &[90, 80, 70]);
    }
}
