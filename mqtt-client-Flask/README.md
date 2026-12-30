# Flask MQTT Client Example

This repository provides a Flask MQTT Client example, featuring automatic reconnect and message
publish functionalities. It's designed for beginners to learn about MQTT integration in Flask
applications, handling both message subscriptions and publishing.

## Features

- Connect to MQTT Broker.
- Subscribe to MQTT topics.
- Publish messages to MQTT topics.
- Automatically reconnect on unexpected disconnection.

## Requirements

- Python 3
- Flask
- Flask-MQTT

## Installation

Clone the repository:

```bash
git clone https://github.com/emqx/MQTT-Client-Examples.git
cd mqtt-client-Flask
```

Install dependencies:

```bash
pip install -r requirements.txt
```

## Running the Application

Start the application:

```bash
python flask_mqtt_app.py
```

The application generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and logs it. broker.emqx.io gives each username its own topic space: to exchange messages with the application from another client, such as MQTTX, use the logged username in that client.

## Usage

- The MQTT client subscribes to a specified topic and logs any received messages.
- Open the homepage, which publishes a message to the topic.

## Contributing

Contributions to this project are welcome. Please open an issue or submit a pull request with your
suggestions.
