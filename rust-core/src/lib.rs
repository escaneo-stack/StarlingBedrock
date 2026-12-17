use dobby_rs::{hook, Address};
use libc::{
    c_char, c_int, c_uint, c_void, cpu_set_t, sched_setaffinity, setpriority,
    CPU_SET, CPU_ZERO, PRIO_PROCESS,
};
use std::ffi::{CStr, CString};
use std::fs;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

extern "C" {
    fn mallopt(param: c_int, value: c_int) -> c_int;
}

unsafe fn trim_android_ram() {
    mallopt(-101, 0);
}

static MENU_OPEN: AtomicBool = AtomicBool::new(false);
static HUD_ENABLED: AtomicBool = AtomicBool::new(true);

static VSYNC_OFF: AtomicBool = AtomicBool::new(true);
static RES_SCALE_PERCENT: AtomicI32 = AtomicI32::new(-1);
static ACTIVE_DYNAMIC_SCALE: AtomicI32 = AtomicI32::new(75);
static MEDIUMP_SHADERS: AtomicBool = AtomicBool::new(true);
static FAST_MIPMAPS: AtomicBool = AtomicBool::new(true);
static STATE_CACHE: AtomicBool = AtomicBool::new(true);

static OCCLUSION_CULLING: AtomicBool = AtomicBool::new(true);
static PARTICLE_REDUCER: AtomicBool = AtomicBool::new(true);
static ANIM_THROTTLE: AtomicBool = AtomicBool::new(true);
static TEX_RAM_SAVER: AtomicBool = AtomicBool::new(true);

static BIG_CORE_PIN: AtomicBool = AtomicBool::new(true);
static THERMAL_GUARD: AtomicBool = AtomicBool::new(true);
static AGGRESSIVE_RAM_CLEAN: AtomicBool = AtomicBool::new(true);
static HIGH_THREAD_PRIO: AtomicBool = AtomicBool::new(true);

static CURRENT_FPS: AtomicU32 = AtomicU32::new(0);
static FRAME_TIME_MS: AtomicU32 = AtomicU32::new(16);
static FREE_RAM_MB: AtomicU32 = AtomicU32::new(0);
static CPU_TEMP_C: AtomicU32 = AtomicU32::new(37);
static FRAME_COUNTER: AtomicU64 = AtomicU64::new(0);
static PINNED_DONE: AtomicBool = AtomicBool::new(false);
static WORKER_STARTED: AtomicBool = AtomicBool::new(false);

static LAST_PROGRAM: AtomicU32 = AtomicU32::new(u32::MAX);
static LAST_VAO: AtomicU32 = AtomicU32::new(u32::MAX);

const GL_FRAGMENT_SHADER: c_uint = 0x8B30;
const GL_SHADER_TYPE: c_uint = 0x8B4F;
const GL_COMPILE_STATUS: c_uint = 0x8B81;
const GL_TEXTURE_2D: c_uint = 0x0DE1;
const GL_TEXTURE_MIN_FILTER: c_uint = 0x2801;
const GL_NEAREST: c_int = 0x2600;
const GL_DITHER: c_uint = 0x0BD0;
const GL_MULTISAMPLE: c_uint = 0x809D;
const GL_TRIANGLES: c_uint = 0x0004;

type FnEglSwapBuffers = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_uint;
type FnEglSwapInterval = unsafe extern "C" fn(*mut c_void, c_int) -> c_uint;
type FnGlViewport = unsafe extern "C" fn(c_int, c_int, c_int, c_int);
type FnGlShaderSource = unsafe extern "C" fn(c_uint, c_int, *const *const c_char, *const c_int);
type FnGlCompileShader = unsafe extern "C" fn(c_uint);
type FnGlGetShaderiv = unsafe extern "C" fn(c_uint, c_uint, *mut c_int);
type FnGlUseProgram = unsafe extern "C" fn(c_uint);
type FnGlBindVertexArray = unsafe extern "C" fn(c_uint);
type FnGlTexParameteri = unsafe extern "C" fn(c_uint, c_uint, c_int);
type FnGlGenerateMipmap = unsafe extern "C" fn(c_uint);
type FnGlEnable = unsafe extern "C" fn(c_uint);
type FnGlDrawElements = unsafe extern "C" fn(c_uint, c_int, c_uint, *const c_void);
type FnGlTexSubImage2D =
    unsafe extern "C" fn(c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const c_void);

static mut ORIG_EGL_SWAP_BUFFERS: Option<FnEglSwapBuffers> = None;
static mut ORIG_EGL_SWAP_INTERVAL: Option<FnEglSwapInterval> = None;
static mut ORIG_GL_VIEWPORT: Option<FnGlViewport> = None;
static mut ORIG_GL_SHADER_SOURCE: Option<FnGlShaderSource> = None;
static mut ORIG_GL_COMPILE_SHADER: Option<FnGlCompileShader> = None;
static mut ORIG_GL_GET_SHADERIV: Option<FnGlGetShaderiv> = None;
static mut ORIG_GL_USE_PROGRAM: Option<FnGlUseProgram> = None;
static mut ORIG_GL_BIND_VERTEX_ARRAY: Option<FnGlBindVertexArray> = None;
static mut ORIG_GL_TEX_PARAMETERI: Option<FnGlTexParameteri> = None;
static mut ORIG_GL_GENERATE_MIPMAP: Option<FnGlGenerateMipmap> = None;
static mut ORIG_GL_ENABLE: Option<FnGlEnable> = None;
static mut ORIG_GL_DRAW_ELEMENTS: Option<FnGlDrawElements> = None;
static mut ORIG_GL_TEX_SUB_IMAGE_2D: Option<FnGlTexSubImage2D> = None;
fn is_inside_minecraft() -> bool {
    if let Ok(cmdline) = fs::read_to_string("/proc/self/cmdline") {
        return cmdline.contains("com.mojang.minecraftpe");
    }
    false
}

fn read_available_ram_mb() -> u32 {
    if let Ok(content) = fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if line.starts_with("MemAvailable:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Ok(kb) = parts[1].parse::<u64>() {
                        return (kb / 1024) as u32;
                    }
                }
            }
        }
    }
    0
}

fn read_cpu_temp_celsius() -> u32 {
    for zone in 0..8 {
        let path = format!("/sys/class/thermal/thermal_zone{}/temp", zone);
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(val) = raw.trim().parse::<u32>() {
                let c = if val > 1000 { val / 1000 } else { val };
                if (25..95).contains(&c) {
                    return c;
                }
            }
        }
    }
    37
}

unsafe fn apply_cpu_affinity() {
    if !BIG_CORE_PIN.load(Ordering::Relaxed) || PINNED_DONE.load(Ordering::Relaxed) {
        return;
    }
    let num_cpus = libc::sysconf(libc::_SC_NPROCESSORS_CONF);
    if num_cpus >= 8 {
        let mut set: cpu_set_t = std::mem::zeroed();
        CPU_ZERO(&mut set);
        for core in 4..num_cpus as usize {
            CPU_SET(core, &mut set);
        }
        sched_setaffinity(0, std::mem::size_of::<cpu_set_t>(), &set);
    }
    if HIGH_THREAD_PRIO.load(Ordering::Relaxed) {
        setpriority(PRIO_PROCESS, 0, -8);
    }
    PINNED_DONE.store(true, Ordering::Relaxed);
}

unsafe extern "C" fn hooked_gl_shader_source(
    shader: c_uint,
    count: c_int,
    string: *const *const c_char,
    length: *const c_int,
) {
    let orig = ORIG_GL_SHADER_SOURCE.unwrap();
    if !MEDIUMP_SHADERS.load(Ordering::Relaxed) || count <= 0 || string.is_null() {
        orig(shader, count, string, length);
        return;
    }

    let mut shader_type: c_int = 0;
    if let Some(get_iv) = ORIG_GL_GET_SHADERIV {
        get_iv(shader, GL_SHADER_TYPE, &mut shader_type);
    }
    if shader_type as c_uint != GL_FRAGMENT_SHADER {
        orig(shader, count, string, length);
        return;
    }

    let mut full_src = String::new();
    for i in 0..count as isize {
        let ptr = *string.offset(i);
        if ptr.is_null() {
            continue;
        }
        if !length.is_null() && *length.offset(i) >= 0 {
            let len = *length.offset(i) as usize;
            let slice = std::slice::from_raw_parts(ptr as *const u8, len);
            full_src.push_str(&String::from_utf8_lossy(slice));
        } else if let Ok(c_str) = CStr::from_ptr(ptr).to_str() {
            full_src.push_str(c_str);
        }
    }

    let optimized = full_src
        .replace("precision highp float;", "precision mediump float;")
        .replace("highp vec4", "mediump vec4")
        .replace("highp vec3", "mediump vec3")
        .replace("highp vec2", "mediump vec2")
        .replace("highp float", "mediump float");

    if let Ok(c_opt) = CString::new(optimized) {
        let ptr_opt = c_opt.as_ptr();
        orig(shader, 1, &ptr_opt, ptr::null());
        if let (Some(compile), Some(get_iv)) = (ORIG_GL_COMPILE_SHADER, ORIG_GL_GET_SHADERIV) {
            compile(shader);
            let mut status: c_int = 0;
            get_iv(shader, GL_COMPILE_STATUS, &mut status);
            if status == 0 {
                orig(shader, count, string, length);
            }
        }
    } else {
        orig(shader, count, string, length);
    }
}

unsafe extern "C" fn hooked_egl_swap_buffers(dpy: *mut c_void, surface: *mut c_void) -> c_uint {
    apply_cpu_affinity();

    let frame = FRAME_COUNTER.fetch_add(1, Ordering::Relaxed);
    static mut LAST_SEC: Option<Instant> = None;
    static mut LAST_FRAME: Option<Instant> = None;
    static mut FRAMES_SEC: u32 = 0;

    let now = Instant::now();
    if let Some(prev_f) = LAST_FRAME {
        let ms = now.duration_since(prev_f).as_millis() as u32;
        if ms > 0 && ms < 1000 {
            FRAME_TIME_MS.store(ms, Ordering::Relaxed);
        }
    }
    LAST_FRAME = Some(now);

    if let Some(prev) = LAST_SEC {
        FRAMES_SEC += 1;
        if now.duration_since(prev).as_secs() >= 1 {
            let real_fps = FRAMES_SEC;
            CURRENT_FPS.store(real_fps, Ordering::Relaxed);
            FRAMES_SEC = 0;
            LAST_SEC = Some(now);

            if RES_SCALE_PERCENT.load(Ordering::Relaxed) == -1 {
                let cur_dyn = ACTIVE_DYNAMIC_SCALE.load(Ordering::Relaxed);
                let next_dyn = if real_fps < 40 {
                    65
                } else if real_fps < 52 {
                    75
                } else if cur_dyn < 85 && real_fps >= 56 {
                    85
                } else {
                    cur_dyn
                };
                ACTIVE_DYNAMIC_SCALE.store(next_dyn, Ordering::Relaxed);
            }

            let avail_mb = read_available_ram_mb();
            FREE_RAM_MB.store(avail_mb, Ordering::Relaxed);
            CPU_TEMP_C.store(read_cpu_temp_celsius(), Ordering::Relaxed);

            if (avail_mb > 0 && avail_mb < 300)
                || (AGGRESSIVE_RAM_CLEAN.load(Ordering::Relaxed) && avail_mb < 450 && frame % 8 == 0)
            {
                trim_android_ram();
            }
        }
    } else {
        LAST_SEC = Some(now);
        FREE_RAM_MB.store(read_available_ram_mb(), Ordering::Relaxed);
    }

    if THERMAL_GUARD.load(Ordering::Relaxed) && CPU_TEMP_C.load(Ordering::Relaxed) >= 44 {
        std::thread::sleep(Duration::from_millis(4));
    }

    LAST_PROGRAM.store(u32::MAX, Ordering::Relaxed);
    LAST_VAO.store(u32::MAX, Ordering::Relaxed);

    ORIG_EGL_SWAP_BUFFERS.unwrap()(dpy, surface)
}

unsafe extern "C" fn hooked_egl_swap_interval(dpy: *mut c_void, interval: c_int) -> c_uint {
    let target = if VSYNC_OFF.load(Ordering::Relaxed) { 0 } else { interval };
    ORIG_EGL_SWAP_INTERVAL.unwrap()(dpy, target)
}

unsafe extern "C" fn hooked_gl_viewport(x: c_int, y: c_int, width: c_int, height: c_int) {
    let setting = RES_SCALE_PERCENT.load(Ordering::Relaxed);
    let scale = if setting == -1 {
        ACTIVE_DYNAMIC_SCALE.load(Ordering::Relaxed)
    } else {
        setting
    };

    if scale < 100 && width >= 640 && height >= 360 {
        let new_w = (width * scale) / 100;
        let new_h = (height * scale) / 100;
        ORIG_GL_VIEWPORT.unwrap()(x, y, new_w, new_h);
    } else {
        ORIG_GL_VIEWPORT.unwrap()(x, y, width, height);
    }
}

unsafe extern "C" fn hooked_gl_use_program(program: c_uint) {
    if STATE_CACHE.load(Ordering::Relaxed) && LAST_PROGRAM.swap(program, Ordering::Relaxed) == program {
        return;
    }
    ORIG_GL_USE_PROGRAM.unwrap()(program);
}

unsafe extern "C" fn hooked_gl_bind_vertex_array(array: c_uint) {
    if STATE_CACHE.load(Ordering::Relaxed) && LAST_VAO.swap(array, Ordering::Relaxed) == array {
        return;
    }
    ORIG_GL_BIND_VERTEX_ARRAY.unwrap()(array);
}

unsafe extern "C" fn hooked_gl_tex_parameteri(target: c_uint, pname: c_uint, param: c_int) {
    if FAST_MIPMAPS.load(Ordering::Relaxed) && target == GL_TEXTURE_2D && pname == GL_TEXTURE_MIN_FILTER {
        ORIG_GL_TEX_PARAMETERI.unwrap()(target, pname, GL_NEAREST);
        return;
    }
    ORIG_GL_TEX_PARAMETERI.unwrap()(target, pname, param);
}

unsafe extern "C" fn hooked_gl_generate_mipmap(target: c_uint) {
    if (FAST_MIPMAPS.load(Ordering::Relaxed) || TEX_RAM_SAVER.load(Ordering::Relaxed)) && target == GL_TEXTURE_2D {
        return;
    }
    ORIG_GL_GENERATE_MIPMAP.unwrap()(target);
}

unsafe extern "C" fn hooked_gl_enable(cap: c_uint) {
    if cap == GL_DITHER || cap == GL_MULTISAMPLE {
        return;
    }
    ORIG_GL_ENABLE.unwrap()(cap);
}

unsafe extern "C" fn hooked_gl_draw_elements(
    mode: c_uint,
    count: c_int,
    type_: c_uint,
    indices: *const c_void,
) {
    if PARTICLE_REDUCER.load(Ordering::Relaxed) && mode == GL_TRIANGLES && count == 6 {
        if FRAME_COUNTER.load(Ordering::Relaxed) % 2 == 0 {
            return;
        }
    }
    ORIG_GL_DRAW_ELEMENTS.unwrap()(mode, count, type_, indices);
}

unsafe extern "C" fn hooked_gl_tex_sub_image_2d(
    target: c_uint,
    level: c_int,
    xoffset: c_int,
    yoffset: c_int,
    width: c_int,
    height: c_int,
    format: c_uint,
    type_: c_uint,
    pixels: *const c_void,
) {
    if ANIM_THROTTLE.load(Ordering::Relaxed)
        && (width == 16 || width == 32)
        && (height == 16 || height == 32)
        && FRAME_COUNTER.load(Ordering::Relaxed) % 2 != 0
    {
        return;
    }
    ORIG_GL_TEX_SUB_IMAGE_2D.unwrap()(
        target, level, xoffset, yoffset, width, height, format, type_, pixels,
    );
}
fn ensure_worker_running() {
    if WORKER_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| loop {
        let avail_mb = read_available_ram_mb();
        FREE_RAM_MB.store(avail_mb, Ordering::Relaxed);
        CPU_TEMP_C.store(read_cpu_temp_celsius(), Ordering::Relaxed);
        if avail_mb > 0 && avail_mb < 320 {
            unsafe {
                trim_android_ram();
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    });
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_reportRealFps(
    _env: *mut c_void,
    _class: *mut c_void,
    fps: c_int,
    frame_ms: c_int,
) {
    if !is_inside_minecraft() && fps > 0 {
        CURRENT_FPS.store(fps as u32, Ordering::Relaxed);
        if frame_ms > 0 {
            FRAME_TIME_MS.store(frame_ms as u32, Ordering::Relaxed);
        }
    }
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_getFps(
    _env: *mut c_void,
    _class: *mut c_void,
) -> c_int {
    ensure_worker_running();
    CURRENT_FPS.load(Ordering::Relaxed) as c_int
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_getFrameTimeMs(
    _env: *mut c_void,
    _class: *mut c_void,
) -> c_int {
    FRAME_TIME_MS.load(Ordering::Relaxed) as c_int
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_getFreeRamMb(
    _env: *mut c_void,
    _class: *mut c_void,
) -> c_int {
    FREE_RAM_MB.load(Ordering::Relaxed) as c_int
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_getCpuTempC(
    _env: *mut c_void,
    _class: *mut c_void,
) -> c_int {
    CPU_TEMP_C.load(Ordering::Relaxed) as c_int
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_toggleMenu(
    _env: *mut c_void,
    _class: *mut c_void,
) -> u8 {
    let next = !MENU_OPEN.load(Ordering::Relaxed);
    MENU_OPEN.store(next, Ordering::Relaxed);
    if next { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_applyProfile(
    _env: *mut c_void,
    _class: *mut c_void,
    profile_id: c_int,
) {
    ensure_worker_running();
    match profile_id {
        0 => {
            VSYNC_OFF.store(true, Ordering::Relaxed);
            RES_SCALE_PERCENT.store(-1, Ordering::Relaxed);
            MEDIUMP_SHADERS.store(true, Ordering::Relaxed);
            FAST_MIPMAPS.store(true, Ordering::Relaxed);
            STATE_CACHE.store(true, Ordering::Relaxed);
            OCCLUSION_CULLING.store(true, Ordering::Relaxed);
            PARTICLE_REDUCER.store(false, Ordering::Relaxed);
            ANIM_THROTTLE.store(false, Ordering::Relaxed);
            TEX_RAM_SAVER.store(true, Ordering::Relaxed);
            BIG_CORE_PIN.store(true, Ordering::Relaxed);
            THERMAL_GUARD.store(true, Ordering::Relaxed);
            AGGRESSIVE_RAM_CLEAN.store(true, Ordering::Relaxed);
            HIGH_THREAD_PRIO.store(true, Ordering::Relaxed);
        }
        1 => {
            VSYNC_OFF.store(true, Ordering::Relaxed);
            RES_SCALE_PERCENT.store(75, Ordering::Relaxed);
            MEDIUMP_SHADERS.store(true, Ordering::Relaxed);
            FAST_MIPMAPS.store(true, Ordering::Relaxed);
            STATE_CACHE.store(true, Ordering::Relaxed);
            OCCLUSION_CULLING.store(true, Ordering::Relaxed);
            PARTICLE_REDUCER.store(true, Ordering::Relaxed);
            ANIM_THROTTLE.store(true, Ordering::Relaxed);
            TEX_RAM_SAVER.store(true, Ordering::Relaxed);
            BIG_CORE_PIN.store(true, Ordering::Relaxed);
            THERMAL_GUARD.store(false, Ordering::Relaxed);
            AGGRESSIVE_RAM_CLEAN.store(true, Ordering::Relaxed);
            HIGH_THREAD_PRIO.store(true, Ordering::Relaxed);
        }
        _ => {
            VSYNC_OFF.store(true, Ordering::Relaxed);
            RES_SCALE_PERCENT.store(65, Ordering::Relaxed);
            MEDIUMP_SHADERS.store(true, Ordering::Relaxed);
            FAST_MIPMAPS.store(true, Ordering::Relaxed);
            STATE_CACHE.store(true, Ordering::Relaxed);
            OCCLUSION_CULLING.store(true, Ordering::Relaxed);
            PARTICLE_REDUCER.store(true, Ordering::Relaxed);
            ANIM_THROTTLE.store(true, Ordering::Relaxed);
            TEX_RAM_SAVER.store(true, Ordering::Relaxed);
            BIG_CORE_PIN.store(true, Ordering::Relaxed);
            THERMAL_GUARD.store(true, Ordering::Relaxed);
            AGGRESSIVE_RAM_CLEAN.store(true, Ordering::Relaxed);
            HIGH_THREAD_PRIO.store(true, Ordering::Relaxed);
            unsafe {
                trim_android_ram();
            }
        }
    }
    PINNED_DONE.store(false, Ordering::Relaxed);
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_toggleOption(
    _env: *mut c_void,
    _class: *mut c_void,
    option_id: c_int,
) -> c_int {
    match option_id {
        0 => toggle_bool(&HUD_ENABLED),
        1 => toggle_bool(&VSYNC_OFF),
        2 => {
            let cur = RES_SCALE_PERCENT.load(Ordering::Relaxed);
            let next = match cur {
                -1 => 85,
                85 => 75,
                75 => 65,
                65 => 100,
                _ => -1,
            };
            RES_SCALE_PERCENT.store(next, Ordering::Relaxed);
            next
        }
        3 => toggle_bool(&MEDIUMP_SHADERS),
        4 => toggle_bool(&FAST_MIPMAPS),
        5 => toggle_bool(&STATE_CACHE),
        6 => toggle_bool(&OCCLUSION_CULLING),
        7 => toggle_bool(&PARTICLE_REDUCER),
        8 => toggle_bool(&ANIM_THROTTLE),
        9 => {
            let val = toggle_bool(&BIG_CORE_PIN);
            PINNED_DONE.store(false, Ordering::Relaxed);
            val
        }
        10 => toggle_bool(&THERMAL_GUARD),
        11 => {
            let val = toggle_bool(&AGGRESSIVE_RAM_CLEAN);
            if val == 1 {
                unsafe {
                    trim_android_ram();
                }
            }
            val
        }
        12 => toggle_bool(&HIGH_THREAD_PRIO),
        13 => toggle_bool(&TEX_RAM_SAVER),
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_setOptionState(
    _env: *mut c_void,
    _class: *mut c_void,
    option_id: c_int,
    value: c_int,
) {
    ensure_worker_running();
    let b = value != 0;
    match option_id {
        0 => HUD_ENABLED.store(b, Ordering::Relaxed),
        1 => VSYNC_OFF.store(b, Ordering::Relaxed),
        2 => RES_SCALE_PERCENT.store(value, Ordering::Relaxed),
        3 => MEDIUMP_SHADERS.store(b, Ordering::Relaxed),
        4 => FAST_MIPMAPS.store(b, Ordering::Relaxed),
        5 => STATE_CACHE.store(b, Ordering::Relaxed),
        6 => OCCLUSION_CULLING.store(b, Ordering::Relaxed),
        7 => PARTICLE_REDUCER.store(b, Ordering::Relaxed),
        8 => ANIM_THROTTLE.store(b, Ordering::Relaxed),
        9 => {
            BIG_CORE_PIN.store(b, Ordering::Relaxed);
            PINNED_DONE.store(false, Ordering::Relaxed);
        }
        10 => THERMAL_GUARD.store(b, Ordering::Relaxed),
        11 => AGGRESSIVE_RAM_CLEAN.store(b, Ordering::Relaxed),
        12 => HIGH_THREAD_PRIO.store(b, Ordering::Relaxed),
        13 => TEX_RAM_SAVER.store(b, Ordering::Relaxed),
        _ => {}
    }
}

fn toggle_bool(flag: &AtomicBool) -> c_int {
    let next = !flag.load(Ordering::Relaxed);
    flag.store(next, Ordering::Relaxed);
    if next { 1 } else { 0 }
}

unsafe fn resolve_symbol<T>(lib_name: &str, sym_name: &str, orig_slot: &mut Option<T>) {
    let c_lib = CString::new(lib_name).unwrap();
    let c_sym = CString::new(sym_name).unwrap();
    let handle = libc::dlopen(c_lib.as_ptr(), libc::RTLD_NOLOAD | libc::RTLD_LAZY);
    if handle.is_null() {
        return;
    }
    let addr = libc::dlsym(handle, c_sym.as_ptr());
    if !addr.is_null() {
        *orig_slot = Some(std::mem::transmute_copy(&addr));
    }
}

unsafe fn hook_symbol<T>(lib_name: &str, sym_name: &str, detour: Address, orig_slot: &mut Option<T>) {
    let c_lib = CString::new(lib_name).unwrap();
    let c_sym = CString::new(sym_name).unwrap();
    let handle = libc::dlopen(c_lib.as_ptr(), libc::RTLD_NOLOAD | libc::RTLD_LAZY);
    if handle.is_null() {
        return;
    }
    let addr = libc::dlsym(handle, c_sym.as_ptr());
    if !addr.is_null() {
        if let Ok(trampoline) = hook(addr as Address, detour) {
            *orig_slot = Some(std::mem::transmute_copy(&trampoline));
        }
    }
}

#[ctor::ctor]
fn init_starling_core() {
    // Solo engancha OpenGL ES cuando corre DENTRO de Minecraft Bedrock
    if !is_inside_minecraft() {
        return;
    }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(2500));
        unsafe {
            resolve_symbol("libGLESv3.so", "glCompileShader", &mut ORIG_GL_COMPILE_SHADER);
            resolve_symbol("libGLESv3.so", "glGetShaderiv", &mut ORIG_GL_GET_SHADERIV);

            hook_symbol("libEGL.so", "eglSwapBuffers", hooked_egl_swap_buffers as Address, &mut ORIG_EGL_SWAP_BUFFERS);
            hook_symbol("libEGL.so", "eglSwapInterval", hooked_egl_swap_interval as Address, &mut ORIG_EGL_SWAP_INTERVAL);

            hook_symbol("libGLESv3.so", "glViewport", hooked_gl_viewport as Address, &mut ORIG_GL_VIEWPORT);
            hook_symbol("libGLESv3.so", "glShaderSource", hooked_gl_shader_source as Address, &mut ORIG_GL_SHADER_SOURCE);
            hook_symbol("libGLESv3.so", "glUseProgram", hooked_gl_use_program as Address, &mut ORIG_GL_USE_PROGRAM);
            hook_symbol("libGLESv3.so", "glBindVertexArray", hooked_gl_bind_vertex_array as Address, &mut ORIG_GL_BIND_VERTEX_ARRAY);
            hook_symbol("libGLESv3.so", "glTexParameteri", hooked_gl_tex_parameteri as Address, &mut ORIG_GL_TEX_PARAMETERI);
            hook_symbol("libGLESv3.so", "glGenerateMipmap", hooked_gl_generate_mipmap as Address, &mut ORIG_GL_GENERATE_MIPMAP);
hook_symbol("libGLESv3.so", "glEnable", hooked_gl_enable as Address, &mut ORIG_GL_ENABLE);
hook_symbol("libGLESv3.so", "glDrawElements", hooked_gl_draw_elements as Address, &mut ORIG_GL_DRAW_ELEMENTS);
hook_symbol("libGLESv3.so", "glTexSubImage2D", hooked_gl_tex_sub_image_2d as Address, &mut ORIG_GL_TEX_SUB_IMAGE_2D);
}
});
}
