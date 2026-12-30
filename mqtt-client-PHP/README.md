# PHP MQTT client usage example

In this example, we provide the sample code for connecting to MQTT Broker through TCP and TLS protocols.

The example selects the client library `php-mqtt/client` with the most downloads on composer, and there are also [some](https://packagist.org/search/?query=mqtt) other excellent libraries based on [Swoole](https://www.swoole.com/) that welcome everyone to use it and submit the sample and list to it.

For more documentation about php-mqtt/client, please refer to [Packagist php-mqtt/client](https://packagist.org/packages/php-mqtt/client).

##  Precondition 

PHP 7.4 or later

## Installation

```bash
composer require php-mqtt/client
```

## Running

```bash
php pubsub_tcp.php
```

The example generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and prints it. broker.emqx.io gives each username its own topic space: to exchange messages with the example from another client, such as MQTTX, use the printed username in that client.

## Reference

[How to use MQTT in PHP](https://www.emqx.com/en/blog/how-to-use-mqtt-in-php)
