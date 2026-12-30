import React from 'react'
import { Card, Button, Form, Input, Row, Col, Select } from 'antd'

/**
 * this demo uses EMQX Public MQTT Broker (https://www.emqx.com/en/mqtt/public-mqtt5-broker), here are the details:
 *
 * Broker host: broker.emqx.io
 * WebSocket port: 8083
 * WebSocket over TLS/SSL port: 8084
 */

// 8 random bytes as 16 hex digits.
const randomHex = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) =>
    b.toString(16).padStart(2, '0')
  ).join('')

// broker.emqx.io gives each username its own topic space.
// Use this username in every client that should exchange messages with this one.
const username = 'emqx-' + randomHex()
console.log(`Username: ${username}`)

class Connection extends React.Component {
  constructor(props) {
    super(props)
    this.state = {
      initialConnectionOptions: {
        // ws or wss
        protocol: 'ws',
        host: 'broker.emqx.io',
        clientId: 'emqx_react_' + randomHex(),
        // ws -> 8083; wss -> 8084
        port: 8083,
        /**
         * By default, EMQX allows clients to connect without authentication.
         * https://docs.emqx.com/en/enterprise/v4.4/advanced/auth.html#anonymous-login
         */
        username,
        password: 'emqx_test',
      },
    }
  }

  formRef = React.createRef()

  handleProtocolChange = (value) => {
    this.formRef.current.setFieldsValue({
      port: value === 'wss' ? 8084 : 8083,
    })
  }

  onFinish = (values) => {
    const { protocol, host, clientId, port, username, password } = values
    const url = `${protocol}://${host}:${port}/mqtt`
    const options = {
      clientId,
      username,
      password,
      clean: true,
      reconnectPeriod: 1000, // ms
      connectTimeout: 30 * 1000, // ms
    }
    this.props.connect(url, options)
  }

  handleConnect = () => {
    this.formRef.current.submit()
  }

  render() {
    const ConnectionForm = (
      <Form
        ref={this.formRef}
        layout="vertical"
        name="basic"
        initialValues={this.state.initialConnectionOptions}
        onFinish={this.onFinish}
      >
        <Row gutter={20}>
          <Col span={8}>
            <Form.Item label="Protocol" name="protocol">
              <Select onChange={this.handleProtocolChange}>
                <Select.Option value="ws">ws</Select.Option>
                <Select.Option value="wss">wss</Select.Option>
              </Select>
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item label="Host" name="host">
              <Input />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item label="Port" name="port">
              <Input />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item label="Client ID" name="clientId">
              <Input />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item label="Username" name="username">
              <Input />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item label="Password" name="password">
              <Input />
            </Form.Item>
          </Col>
        </Row>
      </Form>
    )

    return (
      <Card
        title="Connection"
        actions={[
          <Button type="primary" onClick={this.handleConnect}>
            {this.props.connectBtn}
          </Button>,
          <Button danger onClick={this.props.disconnect}>
            Disconnect
          </Button>,
        ]}
      >
        {ConnectionForm}
      </Card>
    )
  }
}

export default Connection
