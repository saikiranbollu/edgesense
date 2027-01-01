#![no_std]
#![no_main]

#[path = "../../edgesense_m07_dsp/src/dsp.rs"]
mod dsp;

#[path = "../../edgesense_m08_tinyml/src/tinyml.rs"]
mod tinyml;

use core::fmt::Write;
use dsp::{extract_features, lowpass_3tap};
use embassy_executor::Spawner;
use embassy_net::{Config as NetConfig, Ipv4Address, Runner, StackResources, tcp::TcpSocket};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Level, Output, OutputConfig},
    rng::Rng,
    time::Duration as HalDuration,
    timer::timg::{MwdtStage, TimerGroup},
};
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config as WifiConfig, Interface, WifiController,
    sta::StationConfig,
};
use heapless::String;
use static_cell::StaticCell;
use tinyml::{infer, quantize_features};

esp_bootloader_esp_idf::esp_app_desc!();

/// Compile-time Wi-Fi credentials (defaults to Wokwi's open guest AP so builds work out of the box).
const WIFI_SSID: &str = match option_env!("EDGESENSE_SSID") {
    Some(s) => s,
    None => "Wokwi-GUEST",
};
const WIFI_PASSWORD: &str = match option_env!("EDGESENSE_PASSWORD") {
    Some(p) => p,
    None => "",
};

/// Optional telemetry server IPv4 address (e.g. `EDGESENSE_SERVER_IP="192.168.1.50"`).
const SERVER_IP: Option<&str> = option_env!("EDGESENSE_SERVER_IP");
const SERVER_PORT: u16 = 8080;

/// Flash-backed motor vibration windows from Module 07 (16 samples each, milli-g + 1000 mg gravity).
const WINDOWS: [(&str, [i16; 16]); 3] = [
    (
        "HEALTHY_MOTOR",
        [
            1000, 1012, 1016, 1012, 1000, 988, 984, 988,
            1000, 1012, 1016, 1012, 1000, 988, 984, 988,
        ],
    ),
    (
        "BEARING_IMPACTS",
        [
            1000, 996, 1004, 998, 1002, 998, 1004, 2850,
            996, 1004, 998, 1002, 1000, 996, 1004, 998,
        ],
    ),
    (
        "LOOSE_MOUNT_SHAKE",
        [
            1000, 1320, 1460, 1320, 1000, 680, 540, 680,
            1000, 1320, 1460, 1320, 1000, 680, 540, 680,
        ],
    ),
];

static STACK_RESOURCES: StaticCell<StackResources<3>> = StaticCell::new();

fn parse_ipv4(s: &str) -> Option<Ipv4Address> {
    let mut parts = s.split('.');
    let a = parts.next()?.parse::<u8>().ok()?;
    let b = parts.next()?.parse::<u8>().ok()?;
    let c = parts.next()?.parse::<u8>().ok()?;
    let d = parts.next()?.parse::<u8>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(Ipv4Address::new(a, b, c, d))
}

/// Background task that pumps the Embassy TCP/IP stack forever.
#[embassy_executor::task]
async fn net_task(mut runner: Runner<'static, Interface>) {
    runner.run().await
}

/// Background task that associates with Wi-Fi and only reconnects if the link drops.
#[embassy_executor::task]
async fn wifi_task(mut controller: WifiController<'static>) {
    let station_cfg = if WIFI_PASSWORD.is_empty() {
        StationConfig::default()
            .with_ssid(WIFI_SSID.try_into().expect("SSID <= 32 bytes"))
            .with_authentication(AuthenticationMethodConfig::Open)
    } else {
        StationConfig::default()
            .with_ssid(WIFI_SSID.try_into().expect("SSID <= 32 bytes"))
            .with_authentication(AuthenticationMethodConfig::Wpa2Personal(
                WIFI_PASSWORD.try_into().expect("password <= 64 bytes"),
            ))
    };

    controller
        .set_config(&WifiConfig::Station(station_cfg))
        .expect("apply Wi-Fi station config");

    loop {
        if !controller.is_connected() {
            log::info!("Connecting to Wi-Fi SSID '{}'...", WIFI_SSID);
            match controller.connect_async().await {
                Ok(_) => log::info!("Wi-Fi associated!"),
                Err(err) => log::warn!("Wi-Fi connect retry after error: {:?}", err),
            }
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_log::init_uart!(peripherals);

    // First time we enable a heap: esp-radio's precompiled Wi-Fi blobs require dynamic allocation.
    esp_alloc::heap_allocator!(size: 72 * 1024);

    // TIMG0 drives the Embassy / esp-rtos scheduler.
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    // TIMG1 provides our hardware watchdog: if firmware freezes for 10 s, silicon resets the chip.
    let timg1 = TimerGroup::new(peripherals.TIMG1);
    let mut wdt = timg1.wdt;
    wdt.set_timeout(MwdtStage::Stage0, HalDuration::from_millis(10_000));
    wdt.enable();

    let mut led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    let controller =
        WifiController::new(peripherals.WIFI, Default::default()).expect("Wi-Fi controller init");
    let wifi_interface = Interface::station();

    let rng = Rng::new();
    let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());

    let (stack, runner) = embassy_net::new(
        wifi_interface,
        NetConfig::dhcpv4(Default::default()),
        STACK_RESOURCES.init(StackResources::new()),
        seed,
    );

    spawner.spawn(net_task(runner).unwrap());
    spawner.spawn(wifi_task(controller).unwrap());

    log::info!("EdgeSense Module 09 booted: Real DSP + int8 TinyML + Wi-Fi TCP + WDT active");

    let mut rx_buf = [0u8; 512];
    let mut tx_buf = [0u8; 512];
    let mut seq: u32 = 0;

    loop {
        // Pet the hardware watchdog on every healthy telemetry cycle.
        wdt.feed();

        // 1. Run real Module 07 fixed-point DSP + Module 08 int8 TinyML inference.
        let (window_name, raw_window) = WINDOWS[(seq as usize) % WINDOWS.len()];
        let filtered = lowpass_3tap(&raw_window);
        let features = extract_features(&filtered);
        let q_in = quantize_features(
            features.rms_mg,
            features.peak_ac_mg,
            features.crest_factor_x10,
        );
        let (predicted, _logits) = infer(&q_in);

        if predicted.is_fault() {
            led.set_high();
        } else {
            led.set_low();
        }

        // 2. Format compact zero-heap JSON telemetry payload.
        let mut body: String<160> = String::new();
        let _ = write!(
            body,
            "{{\"device\":\"edgesense-c3\",\"seq\":{},\"src\":\"{}\",\"rms\":{},\"peak\":{},\"class\":\"{}\",\"alert\":{}}}",
            seq,
            window_name,
            features.rms_mg,
            features.peak_ac_mg,
            predicted.as_str(),
            predicted.is_fault()
        );

        // 3. Transmit over a real TCP HTTP/1.1 POST when DHCP + EDGESENSE_SERVER_IP are ready.
        if let Some(cfg) = stack.config_v4() {
            if let Some(ip) = SERVER_IP.and_then(parse_ipv4) {
                let mut socket = TcpSocket::new(stack, &mut rx_buf, &mut tx_buf);
                socket.set_timeout(Some(Duration::from_secs(3)));

                match socket.connect((ip, SERVER_PORT)).await {
                    Ok(()) => {
                        let mut req: String<320> = String::new();
                        let _ = write!(
                            req,
                            "POST /telemetry HTTP/1.1\r\nHost: {}:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            ip,
                            SERVER_PORT,
                            body.len(),
                            body
                        );
                        // Loop until all bytes are sent so partial TCP writes never truncate HTTP POST.
                        let mut written = 0usize;
                        let bytes = req.as_bytes();
                        let mut write_err = None;
                        while written < bytes.len() {
                            match socket.write(&bytes[written..]).await {
                                Ok(0) => {
                                    write_err = Some("EOF");
                                    break;
                                }
                                Ok(n) => written += n,
                                Err(_) => {
                                    write_err = Some("TCP write error");
                                    break;
                                }
                            }
                        }
                        if let Some(err) = write_err {
                            log::warn!("{} after {}/{} bytes", err, written, bytes.len());
                        } else {
                            let _ = socket.flush().await;
                            log::info!("HTTP POST sent [local={}] -> {}:{} {}", cfg.address.address(), ip, SERVER_PORT, body);
                        }
                        socket.close();
                    }
                    Err(e) => log::warn!("TCP connect {}:{} failed: {:?} | body={}", ip, SERVER_PORT, e, body),
                }
            } else {
                log::info!("Wi-Fi ready [ip={}] (set EDGESENSE_SERVER_IP to POST): {}", cfg.address.address(), body);
            }
        } else {
            log::info!("DHCP pending | {}", body);
        }

        seq = seq.wrapping_add(1);
        Timer::after(Duration::from_secs(2)).await;
    }
}
