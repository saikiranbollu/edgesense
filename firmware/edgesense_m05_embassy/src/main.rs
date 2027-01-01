#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_sync::{
    blocking_mutex::raw::CriticalSectionRawMutex,
    channel::Channel,
    signal::Signal,
};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    timer::timg::TimerGroup,
};

esp_bootloader_esp_idf::esp_app_desc!();

/// Zero-heap bounded queue carrying raw vibration peaks from sampler -> alert task.
static SAMPLE_CHANNEL: Channel<CriticalSectionRawMutex, i16, 8> = Channel::new();

/// Single-slot async signal raised when the operator presses the GPIO 9 ACK button.
static ACK_SIGNAL: Signal<CriticalSectionRawMutex, ()> = Signal::new();

/// Deterministic vibration waveform stored in Flash (milli-g).
const RECORDED_PEAKS_MG: [i16; 12] = [
    120, 145, 190, 210, 640, 710, 180, 155, 130, 690, 220, 140,
];

const ALERT_THRESHOLD_MG: i16 = 500;

/// Task 1: Samples motor vibration every 400 ms without blocking the CPU.
#[embassy_executor::task]
async fn sensor_sampler_task() {
    let mut index: usize = 0;

    loop {
        let peak_mg = RECORDED_PEAKS_MG[index];
        index = (index + 1) % RECORDED_PEAKS_MG.len();

        SAMPLE_CHANNEL.send(peak_mg).await;
        Timer::after(Duration::from_millis(400)).await;
    }
}

/// Task 2: Sleeps until the GPIO 9 button falls, debounces, then signals ACK.
#[embassy_executor::task]
async fn button_ack_task(mut button: Input<'static>) {
    loop {
        button.wait_for_falling_edge().await;
        Timer::after(Duration::from_millis(40)).await;

        if button.is_low() {
            log::info!("Button ACK pressed on GPIO 9");
            ACK_SIGNAL.signal(());
        }
    }
}

/// Task 3: Races incoming vibration samples against operator ACK presses.
#[embassy_executor::task]
async fn alert_controller_task(mut led: Output<'static>) {
    let mut alert_latched = false;

    loop {
        match select(SAMPLE_CHANNEL.receive(), ACK_SIGNAL.wait()).await {
            Either::First(peak_mg) => {
                if peak_mg >= ALERT_THRESHOLD_MG {
                    alert_latched = true;
                    led.set_high();
                    log::warn!("ALERT latched — peak={} mg (>= {} mg)", peak_mg, ALERT_THRESHOLD_MG);
                } else {
                    log::info!("Sample={} mg (alert_latched={})", peak_mg, alert_latched);
                }
            }
            Either::Second(()) => {
                if alert_latched {
                    alert_latched = false;
                    led.set_low();
                    log::info!("Alert cleared by operator — GPIO 10 LED OFF");
                }
            }
        }
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_log::init_uart!(peripherals);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());
    let button = Input::new(
        peripherals.GPIO9,
        InputConfig::default().with_pull(Pull::Up),
    );

    log::info!("EdgeSense Module 05: Embassy async multitasking booted");

    spawner.spawn(sensor_sampler_task().unwrap());
    spawner.spawn(button_ack_task(button).unwrap());
    spawner.spawn(alert_controller_task(led).unwrap());

    // Main task can keep a low-frequency heartbeat while all three tasks run cooperatively.
    loop {
        Timer::after(Duration::from_secs(5)).await;
        log::info!("Heartbeat: executor healthy");
    }
}
