# Node.js MQTT Client Examples

In this example we provide example code for TCP, Websocket, TLS, and Websockets protocols to connect to the MQTT Broker. There are separate files for using TLS and two-way TLS authentication: `index-tls.js` and `index-tls-two-way.js`.

For more documentation on the use of the Javascript MQTT.js client, see the [Javascript Client - documentation](https://github.com/mqttjs/MQTT.js)

## Installation

- Install Node.js and NPM

- Installation dependencies

  ```bash
  npm install
  // or use yarn
  yarn
  ```

- Start

  ```bash
  npm start
  // or use yarn
  yarn start
  ```

## Usage

For basic usage (TCP or Websocket), use the index.js file:

```bash
node index.js
```

For a TLS connection, use the index-tls.js file:

```bash
node index-tls.js
```

For a two-way TLS connection, use the index-tls-two-way.js file:

```bash
node index-tls-two-way.js
```

The example generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and prints it. broker.emqx.io gives each username its own topic space: to exchange messages with the example from another client, such as MQTTX, use the printed username in that client.
