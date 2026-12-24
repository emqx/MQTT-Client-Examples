//! The Nucleo-H563ZI: clocks, Ethernet, chip temperature and LED.

use defmt::{info, unwrap};
use embassy_executor::Spawner;
use embassy_net::{Runner, Stack, StackResources};
use embassy_stm32::adc::{Adc, AdcConfig, Averaging, SampleTime, Temperature};
use embassy_stm32::eth::{self, Ethernet, GenericPhy, PacketQueue, Sma};
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::peripherals::{ADC1, ETH, ETH_SMA, RNG};
use embassy_stm32::rng::{self, Rng};
use embassy_stm32::{bind_interrupts, pac};
use embassy_time::Timer;
use static_cell::StaticCell;

#[global_allocator]
static HEAP: embedded_alloc::LlffHeap = embedded_alloc::LlffHeap::empty();

bind_interrupts!(struct Irqs {
    ETH => eth::InterruptHandler;
    RNG => rng::InterruptHandler<RNG>;
});

type Device = Ethernet<'static, ETH, GenericPhy<Sma<'static, ETH_SMA>>>;

pub struct Board {
    /// Derived from the chip's factory-programmed unique ID.
    pub id: u32,
    pub stack: &'static Stack<'static>,
    pub thermometer: Thermometer,
    /// The green LED, LD1.
    pub led: Output<'static>,
    #[cfg(feature = "tls")]
    pub rng: &'static mut Rng<'static, RNG>,
}

/// Starts the board and waits until it has an IP address.
pub async fn init(spawner: Spawner) -> Board {
    init_heap();
    let p = embassy_stm32::init(clocks());

    let uid = pac::UID;
    let id = uid.uid(0).read() ^ uid.uid(1).read() ^ uid.uid(2).read();

    let mut rng = Rng::new(p.RNG, Irqs);
    let mut seed = [0; 8];
    rng.fill_bytes(&mut seed);

    // A locally administered MAC address, different for each chip.
    let [a, b, c, d] = id.to_be_bytes();
    static PACKETS: StaticCell<PacketQueue<4, 4>> = StaticCell::new();
    let device = Ethernet::new(
        PACKETS.init(PacketQueue::new()),
        p.ETH,
        Irqs,
        p.PA1,  // REF_CLK
        p.PA7,  // CRS_DV
        p.PC4,  // RXD0
        p.PC5,  // RXD1
        p.PG13, // TXD0
        p.PB15, // TXD1
        p.PG11, // TX_EN
        [0x02, 0x00, a, b, c, d],
        p.ETH_SMA,
        p.PA2, // MDIO
        p.PC1, // MDC
    );

    // Sockets: DHCP, DNS, MQTT, and SNTP for the TLS build.
    static RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();
    static STACK: StaticCell<Stack<'static>> = StaticCell::new();
    let (stack, runner) = embassy_net::new(
        device,
        embassy_net::Config::dhcpv4(Default::default()),
        RESOURCES.init(StackResources::new()),
        u64::from_le_bytes(seed),
    );
    let stack = STACK.init(stack);
    spawner.spawn(unwrap!(network(runner)));

    info!("waiting for an IP address, is the Ethernet cable plugged in?");
    stack.wait_config_up().await;
    if let Some(config) = stack.config_v4() {
        info!("IP address: {}", config.address);
    }

    #[cfg(feature = "tls")]
    static RNG_CELL: StaticCell<Rng<'static, RNG>> = StaticCell::new();

    // A single reading jumps by about 1 °C, so let the ADC average 64 of them.
    let averaging = AdcConfig {
        averaging: Some(Averaging::Samples64),
        ..Default::default()
    };
    let adc = Adc::new_with_config(p.ADC1, averaging);

    Board {
        id,
        stack,
        thermometer: Thermometer::new(adc).await,
        led: Output::new(p.PB0, Level::Low, Speed::Low),
        #[cfg(feature = "tls")]
        rng: RNG_CELL.init(rng),
    }
}

#[embassy_executor::task]
async fn network(mut runner: Runner<'static, Device>) -> ! {
    runner.run().await
}

/// The temperature sensor inside the STM32.
///
/// It measures the chip, not the room, so expect it to read above room
/// temperature.
pub struct Thermometer {
    adc: Adc<'static, ADC1>,
    channel: Temperature,
    /// ADC readings at 30 °C and 130 °C, stored in the chip at the factory.
    calibration: (f32, f32),
}

impl Thermometer {
    async fn new(adc: Adc<'static, ADC1>) -> Self {
        let channel = adc.enable_temperature();
        Timer::after_micros(100).await; // The sensor needs 26 µs to settle.

        // SAFETY: TS_CAL1 and TS_CAL2, read-only factory data at the addresses
        // ST's own driver uses (stm32h5xx_ll_adc.h). They must be read as 16-bit
        // values, and with the instruction cache off, as it is here.
        let calibration = unsafe {
            (
                f32::from((0x08FF_F814 as *const u16).read_volatile()),
                f32::from((0x08FF_F818 as *const u16).read_volatile()),
            )
        };
        Self {
            adc,
            channel,
            calibration,
        }
    }

    /// The chip temperature in °C, to one decimal place.
    pub fn read(&mut self) -> f32 {
        let raw = self
            .adc
            .blocking_read(&mut self.channel, SampleTime::CYCLES247_5);
        // The factory calibrated at 3.3 V, which is also this board's supply.
        let (at_30, at_130) = self.calibration;
        let celsius = 30.0 + (f32::from(raw) - at_30) * 100.0 / (at_130 - at_30);
        (celsius * 10.0) as i32 as f32 / 10.0
    }
}

/// 250 MHz from the 8 MHz clock that the on-board debug probe supplies.
fn clocks() -> embassy_stm32::Config {
    use embassy_stm32::rcc::*;
    use embassy_stm32::time::Hertz;

    let mut config = embassy_stm32::Config::default();
    config.rcc.hsi = None;
    config.rcc.hsi48 = Some(Default::default()); // For the random number generator.
    config.rcc.hse = Some(Hse {
        freq: Hertz(8_000_000),
        mode: HseMode::BypassDigital,
    });
    config.rcc.pll1 = Some(Pll {
        source: PllSource::HSE,
        prediv: PllPreDiv::DIV2,
        mul: PllMul::MUL125,
        divp: Some(PllDiv::DIV2),
        divq: Some(PllDiv::DIV2),
        divr: None,
    });
    config.rcc.sys = Sysclk::PLL1_P;
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    config.rcc.apb1_pre = APBPrescaler::DIV1;
    config.rcc.apb2_pre = APBPrescaler::DIV1;
    config.rcc.apb3_pre = APBPrescaler::DIV1;
    config.rcc.voltage_scale = VoltageScale::Scale0;
    // The ADC would otherwise run from the 250 MHz bus clock, far above its limit.
    config.rcc.mux.adcdacsel = mux::Adcdacsel::HSE;
    config
}

fn init_heap() {
    use core::mem::MaybeUninit;
    const SIZE: usize = 64 * 1024;
    static mut MEMORY: [MaybeUninit<u8>; SIZE] = [MaybeUninit::uninit(); SIZE];
    // SAFETY: called once, before anything allocates; nothing else uses MEMORY.
    unsafe { HEAP.init(&raw mut MEMORY as usize, SIZE) }
}
