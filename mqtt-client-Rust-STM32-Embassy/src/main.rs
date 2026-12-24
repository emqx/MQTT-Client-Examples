//! An STM32 Nucleo-H563ZI as an MQTT client for EMQX.
//!
//! Once per second the board publishes the temperature of its own chip. It also
//! subscribes to a command topic: `on` and `off` switch the green LED.
//!
//! `messages.rs` holds the two message types, `board.rs` the hardware setup.

#![no_std]
#![no_main]

extern crate alloc;

mod board;
mod messages;

use aimdb_core::AimDbBuilder;
use aimdb_data_contracts::{Key, publish, subscribe};
use aimdb_embassy_adapter::net::EmbassyNet;
use aimdb_embassy_adapter::{EmbassyAdapter, EmbassyBufferType, EmbassyRecordRegistrarExtCustom};
use aimdb_mqtt_connector::MqttConnector;
use alloc::{format, sync::Arc};
use defmt::{info, unwrap};
use embassy_executor::Spawner;
use messages::{LedCommand, Temperature};
use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

// EMQX's free public broker. Anyone can read and write its topics, so use your
// own broker for anything that matters.
const HOST: &str = "broker.emqx.io";
const USERNAME: &str = "emqx";
const PASSWORD: &str = "public";

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let board = board::init(spawner).await;
    let (mut thermometer, mut led) = (board.thermometer, board.led);

    // The ID comes from the chip, so two boards never share a client ID or topic.
    let client_id = format!("stm32-{:08x}", board.id);
    let temperature_topic = format!("{client_id}/temperature");
    let led_topic = format!("{client_id}/led");

    // 1. The connection. It reconnects and subscribes again by itself.
    static RX: StaticCell<[u8; 4096]> = StaticCell::new();
    static TX: StaticCell<[u8; 4096]> = StaticCell::new();
    let tcp = EmbassyNet::tcp(*board.stack, RX.init([0; 4096]), TX.init([0; 4096]));

    #[cfg(not(feature = "tls"))]
    let mqtt = MqttConnector::new(format!("mqtt://{HOST}:1883")).transport(tcp);

    #[cfg(feature = "tls")]
    let mqtt = {
        use aimdb_mqtt_connector::TlsOptions;
        static CA: &[u8] = include_bytes!("../broker.emqx.io-ca.der");
        static TLS_RX: StaticCell<[u8; 16_640]> = StaticCell::new();
        static TLS_TX: StaticCell<[u8; 4096]> = StaticCell::new();
        let options = TlsOptions::new(
            board.rng,
            CA,
            TLS_RX.init_with(|| [0; 16_640]),
            TLS_TX.init_with(|| [0; 4096]),
        )
        // The board has no clock that survives a reset, and checking a
        // certificate needs the date.
        .with_sntp(board.stack, "pool.ntp.org");
        MqttConnector::new(format!("mqtts://{HOST}:8883")).tls(tcp, options)
    };

    let mut db = AimDbBuilder::new().runtime(Arc::new(EmbassyAdapter::new()));
    let mqtt = db.connect(
        mqtt.with_client_id(client_id)
            .with_credentials(USERNAME, PASSWORD),
    );

    // 2. Publish: a temperature reading every second.
    db.configure(Key::<Temperature>::new("temperature"), |reg| {
        reg.buffer_sized::<1, 1>(EmbassyBufferType::SingleLatest)
            .source(move |ctx, producer| async move {
                loop {
                    let celsius = thermometer.read();
                    info!("chip temperature: {} °C", celsius);
                    producer.produce(Temperature { celsius });
                    ctx.time().sleep_secs(1).await;
                }
            })
            .output(publish(mqtt, &temperature_topic));
    });

    // 3. Subscribe: `on` and `off` switch the LED.
    db.configure(Key::<LedCommand>::new("led"), |reg| {
        reg.buffer_sized::<1, 1>(EmbassyBufferType::SingleLatest)
            .input(subscribe(mqtt, &led_topic))
            .tap(move |_ctx, mut commands| async move {
                while let Ok(command) = commands.recv().await {
                    match command.value {
                        LedCommand::On => led.set_high(),
                        LedCommand::Off => led.set_low(),
                    }
                    info!("LED on: {}", led.is_set_high());
                }
            });
    });

    info!("publishing to   {}", temperature_topic.as_str());
    info!("subscribing to  {}", led_topic.as_str());
    unwrap!(db.run().await);
}
