# C# MQTT client examples
In this example we provide example code for C# to subscribe to topics and send messages.
For more documentation on the use of the MQTTnet client, see the [MQTTnet - documentation](https://github.com/dotnet/MQTTnet)


## Run
Execute the following command in the publish or subscribe directory
```bash
dotnet run
```

The examples generate a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and print it. broker.emqx.io gives each username its own topic space: to exchange messages with an example from another client, such as MQTTX, use the printed username in that client.

To let the publisher reach the subscriber, start the subscriber first, then pass the username it prints to the publisher:
```bash
# in the subscribe directory
dotnet run
# in the publish directory, in another terminal
dotnet run -- <printed username>
```
