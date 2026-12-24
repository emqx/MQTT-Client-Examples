# STM32 MQTT Client Example (Rust, Embassy)

In this example an STM32 Nucleo-H563ZI connects to the MQTT broker over Ethernet, using async Rust on the bare chip with [Embassy](https://embassy.dev). The board:

* publishes the temperature of its own chip every second
* subscribes to a command topic, where `on` and `off` switch the green LED
* connects and subscribes again by itself after the connection drops

No extra parts are needed: the STM32 has a temperature sensor built in. It measures the chip, so expect it to read above room temperature.

## Prerequisites

* A [Nucleo-H563ZI](https://www.st.com/en/evaluation-tools/nucleo-h563zi.html) board
* An Ethernet cable to a network with DHCP and internet access
* A USB cable to the board's ST-LINK port
* [Rust](https://rustup.rs). The right version and target install themselves on the first build.
* [probe-rs](https://probe.rs/docs/getting-started/installation/) to flash the board and show its log

## Run

From this directory:

```bash
cargo run --release
```

The log shows the board's two topics. The ID in them comes from the chip, so yours will differ:

```text
IP address: 192.168.1.50/24
publishing to   stm32-0badcafe/temperature
subscribing to  stm32-0badcafe/led
chip temperature: 31.4 °C
```

Watch the temperature with any MQTT client, for example [MQTTX CLI](https://mqttx.app/cli). Replace the ID with yours:

```bash
mqttx sub -h broker.emqx.io -t 'stm32-0badcafe/temperature'
```

Switch the LED:

```bash
mqttx pub -h broker.emqx.io -t 'stm32-0badcafe/led' -m 'on'
mqttx pub -h broker.emqx.io -t 'stm32-0badcafe/led' -m 'off'
```

`broker.emqx.io` is a free public broker: anyone can read these topics and switch your LED. To use your own broker, change `HOST`, `USERNAME` and `PASSWORD` in `src/main.rs`.

## TLS

```bash
cargo run --release --features tls
```

This connects to port 8883 and checks the broker's certificate against `broker.emqx.io-ca.der`. The board first gets the time from `pool.ntp.org`, because checking a certificate needs the date. For another broker, replace the file with its root CA:

```bash
openssl x509 -in ca.crt -outform DER -out broker.emqx.io-ca.der
```

The broker must support TLS 1.3. Keep `--release`: without it, this variant takes very long to compile.

## Code

| File              | Contents                                                   |
|-------------------|------------------------------------------------------------|
| `src/main.rs`     | The connection, the published and the subscribed topic     |
| `src/messages.rs` | The two message types and their format                     |
| `src/board.rs`    | Clocks, Ethernet, temperature sensor and LED of the Nucleo |

The MQTT client is part of [AimDB](https://github.com/aimdb-dev/aimdb), an open-source Rust library that links typed records to topics. This example is written by AimDB's maintainer.
