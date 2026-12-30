# QT MQTT client examples 

## Qt install

- All platform Qt5.7 can find [here](https://download.qt.io/new_archive/qt/5.7/5.7.0/). if your platform is ubuntu20.04, you can download qt downloader by run:

  ```shell
  wget https://download.qt.io/new_archive/qt/5.7/5.7.0/qt-opensource-linux-x64-5.7.0.run
  ```

- then, we change the execution authority of qt-opensource-linux-x64-5.7.0.run and execute.

  ```shell
  sudo chmod u+x qt-opensource-linux-x64-5.7.0.run
  ./qt-opensource-linux-x64-5.7.0.run
  ```

- find your qmake installed path, set qmake run path.

  ```shell
  PATH=$PATH:$PWD
  export PATH
  ```

## Get qmqtt 

```shell
git clone https://github.com/emqx/qmqtt.git
```

## Compile qmqtt

```shell
cd qmqtt
qmake
make
sudo make install
```

## Get sample code

```shell
git clone https://github.com/emqx/MQTT-Client-Examples.git
```

## Compile sample

```shell
cd MQTT-Client-Examples/mqtt-client-Qt/
mkdir build
cd build
qmake ..
make
./client/qmqtt_example
```

when you run qmqtt_example, make sure a local broker can access.

`qmqtt_example` generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and prints it. broker.emqx.io gives each username its own topic space: start the subscriber first, then pass the username it prints to the publisher, and use the same username in any other client, such as MQTTX, that should exchange messages with them.

```shell
./client/qmqtt_example sub
# in another terminal
./client/qmqtt_example pub <printed username>
```
