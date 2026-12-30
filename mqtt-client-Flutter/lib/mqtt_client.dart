import 'package:mqtt_client/mqtt_client.dart';
import 'package:mqtt_client/mqtt_server_client.dart';
import 'package:flutter/services.dart';
import 'dart:io';
import 'dart:math';

final Random _random = Random.secure();

// 8 random bytes as 16 hex digits.
String _randomHex() => List.generate(
  8,
  (_) => _random.nextInt(256).toRadixString(16).padLeft(2, '0'),
).join();

// broker.emqx.io gives each username its own topic space.
// Use this username in every client that should exchange messages with this one.
final String mqttUsername = 'emqx-${_randomHex()}';
final String mqttClientId = 'flutter_client_${_randomHex()}';

Future<MqttClient> connect() async {
  MqttServerClient client =
      MqttServerClient.withPort('broker.emqx.io', mqttClientId, 1883);
  client.logging(on: true);
  client.onConnected = onConnected;
  client.onDisconnected = onDisconnected;
  client.onUnsubscribed = onUnsubscribed;
  client.onSubscribed = onSubscribed;
  client.onSubscribeFail = onSubscribeFail;
  client.pongCallback = pong;

  final connMess = MqttConnectMessage()
      .withClientIdentifier(mqttClientId)
      .authenticateAs(mqttUsername, "test")
      .keepAliveFor(60)
      .withWillTopic('willtopic')
      .withWillMessage('My Will message')
      .startClean()
      .withWillQos(MqttQos.atLeastOnce);
  client.connectionMessage = connMess;

  // If you want to use TLS connection, use the following code

  // Security context
  // List<int> caBytes = await loadBytes('assets/certs/server-ca.crt');
  // List<int> clientCertBytes = await loadBytes('assets/certs/client.crt');
  // List<int> clientKeyBytes = await loadBytes('assets/certs/client.key');
  // SecurityContext context = new SecurityContext()
  //   ..setTrustedCertificatesBytes(caBytes)
  //   ..usePrivateKeyBytes(clientKeyBytes)
  //   ..useCertificateChainBytes(clientCertBytes);
  // client.secure = true;
  // client.securityContext = context;

  try {
    print('Username: $mqttUsername');
    print('Connecting');
    await client.connect();
  } catch (e) {
    print('Exception: $e');
    client.disconnect();
  }

  if (client.connectionStatus.state == MqttConnectionState.connected) {
    print('EMQX client connected');
    client.updates.listen((List<MqttReceivedMessage<MqttMessage>> c) {
      final MqttPublishMessage message = c[0].payload;
      final payload =
          MqttPublishPayload.bytesToStringAsString(message.payload.message);

      print('Received message:$payload from topic: ${c[0].topic}>');
    });

    client.published.listen((MqttPublishMessage message) {
      print('published');
      final payload =
          MqttPublishPayload.bytesToStringAsString(message.payload.message);
      print(
          'Published message: $payload to topic: ${message.variableHeader.topicName}');
    });
  } else {
    print(
        'EMQX client connection failed - disconnecting, status is ${client.connectionStatus}');
    client.disconnect();
    exit(-1);
  }

  return client;
}

Future<List<int>> loadBytes(String assetPath) async {
  ByteData data = await rootBundle.load(assetPath);
  List<int> bytes = data.buffer.asUint8List();
  return bytes;
}

void onConnected() {
  print('Connected');
}

void onDisconnected() {
  print('Disconnected');
}

void onSubscribed(String topic) {
  print('Subscribed topic: $topic');
}

void onSubscribeFail(String topic) {
  print('Failed to subscribe topic: $topic');
}

void onUnsubscribed(String topic) {
  print('Unsubscribed topic: $topic');
}

void pong() {
  print('Ping response client callback invoked');
}
