import {Component} from '@angular/core';
import {
  IMqttMessage,
  IMqttServiceOptions,
  MqttService,
  IPublishOptions,
} from 'ngx-mqtt';
import {MatSnackBar} from '@angular/material/snack-bar';
import {IClientSubscribeOptions} from 'mqtt-browser';
import {Subscription} from 'rxjs';

// 8 个随机字节，转为 16 位十六进制字符串。
const randomHex = () => Array.from(crypto.getRandomValues(new Uint8Array(8)),
  (b) => b.toString(16).padStart(2, '0')).join('');

// broker.emqx.io 为每个用户名提供独立的主题空间。
// 需要与本客户端互通消息的其他客户端，请使用同一个用户名。
export const username = 'emqx-' + randomHex();
console.log(`Username: ${username}`);
export const clientId = 'mqttx_' + randomHex();

@Component({
  selector: 'app-root',
  templateUrl: './app.component.html',
  styleUrls: ['./app.component.scss'],
})
export class AppComponent {
  constructor(private _mqttService: MqttService, private _snackBar: MatSnackBar) {
    this.client = this._mqttService;
  }

  private curSubscription: Subscription | undefined;
  connection = {
    hostname: 'broker.emqx.io',
    port: 8083,
    path: '/mqtt',
    clean: true, // 保留会话
    connectTimeout: 4000, // 超时时间
    reconnectPeriod: 4000, // 重连时间间隔
    // 认证信息
    clientId,
    username,
    password: 'emqx_test',
    protocol: 'ws',
  }
  subscription = {
    topic: 'topictest/browser',
    qos: 0,
  };
  publish = {
    topic: 'topictest/browser',
    qos: 0,
    payload: '{ "msg": "Hello, I am browser." }',
  };
  receiveNews = '';
  qosList = [
    {label: 0, value: 0},
    {label: 1, value: 1},
    {label: 2, value: 2},
  ];
  client: MqttService | undefined;
  isConnection = false;
  subscribeSuccess = false;

  // 创建连接
  createConnection() {
    // 连接字符串, 通过协议指定使用的连接方式
    // ws 未加密 WebSocket 连接
    // wss 加密 WebSocket 连接
    // mqtt 未加密 TCP 连接
    // mqtts 加密 TCP 连接
    // wxs 微信小程序连接
    // alis 支付宝小程序连接
    try {
      this.client?.connect(this.connection as IMqttServiceOptions)
    } catch (error) {
      console.log('mqtt.connect error', error);
    }
    this.client?.onConnect.subscribe(() => {
      this.isConnection = true
      console.log('Connection succeeded!');
    });
    this.client?.onError.subscribe((error: any) => {
      this.isConnection = false
      console.log('Connection failed', error);
    });
    this.client?.onMessage.subscribe((packet: any) => {
      this.receiveNews = this.receiveNews.concat([packet.payload.toString(), '\n'].join())
      console.log(`Received message ${packet.payload.toString()} from topic ${packet.topic}`)
    })
  }

  // 订阅主题
  doSubscribe() {
    const {topic, qos} = this.subscription
    if (!this.client) {
      this._snackBar.open('There is no mqtt client available...', 'close');
      return;
    }
    this.curSubscription = this.client.observe(topic, {qos} as IClientSubscribeOptions)
      .subscribe((message: IMqttMessage) => {
        this.subscribeSuccess = true
        const msg = ['Received message: ', message.payload.toString()].join(' ');
        this._snackBar.open(msg, 'close');
        console.log(message);
      });
  }

  // 取消订阅
  doUnSubscribe() {
    this.curSubscription?.unsubscribe()
    this.subscribeSuccess = false
  }

  // 发送消息
  doPublish() {
    const {topic, qos, payload} = this.publish
    console.log(this.publish)
    this.client?.unsafePublish(topic, payload, {qos} as IPublishOptions)
  }

  // 断开连接
  destroyConnection() {
    try {
      this.client?.disconnect(true)
      this.isConnection = false
      console.log('Successfully disconnected!')
    } catch (error: any) {
      console.log('Disconnect failed', error.toString())
    }
  }
}
