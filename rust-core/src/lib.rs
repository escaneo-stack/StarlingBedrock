use libc::{c_int, c_void, cpu_set_t, sched_setaffinity, setpriority, CPU_SET, CPU_ZERO, PRIO_PROCESS};
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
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

static CURRENT_FPS: AtomicU32 = AtomicU32::new(60);
static FRAME_TIME_MS: AtomicU32 = AtomicU32::new(16);
static FREE_RAM_MB: AtomicU32 = AtomicU32::new(0);
static CPU_TEMP_C: AtomicU32 = AtomicU32::new(37);
static WORKER_STARTED: AtomicBool = AtomicBool::new(false);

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
    if !BIG_CORE_PIN.load(Ordering::Relaxed) {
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
}

fn ensure_worker_running() {
    if WORKER_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        unsafe {
            apply_cpu_affinity();
        }
        let mut tick: u64 = 0;
        loop {
            let start = Instant::now();
            let avail_mb = read_available_ram_mb();
            FREE_RAM_MB.store(avail_mb, Ordering::Relaxed);
            CPU_TEMP_C.store(read_cpu_temp_celsius(), Ordering::Relaxed);

            if (avail_mb > 0 && avail_mb < 320)
                || (AGGRESSIVE_RAM_CLEAN.load(Ordering::Relaxed) && tick % 8 == 0)
            {
                unsafe {
                    trim_android_ram();
                }
            }

            tick += 1;
            let elapsed = start.elapsed();
            if elapsed < Duration::from_secs(1) {
                std::thread::sleep(Duration::from_secs(1) - elapsed);
            }
        }
    });
}
#[no_mangle]
pub extern "C" fn Java_com_starling_bedrock_StarlingBridge_reportRealFps(
    _env: *mut c_void,
    _class: *mut c_void,
    fps: c_int,
    frame_ms: c_int,
) {
    if fps > 0 {
        CURRENT_FPS.store(fps as u32, Ordering::Relaxed);
    }
    if frame_ms > 0 {
        FRAME_TIME_MS.store(frame_ms as u32, Ordering::Relaxed);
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
        9 => toggle_bool(&BIG_CORE_PIN),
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
        9 => BIG_CORE_PIN.store(b, Ordering::Relaxed),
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
