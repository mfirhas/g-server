## Testing Logging and Tracing

| logging | tracing | capture_log | result | desc                                                  |
| ------- | ------- | ----------- | ------ | ----------------------------------------------------- |
| false   | false   | false       |   ✅   | nothing printed.                                      |
| false   | false   | true        |   ✅   | nothing printed.                                      |
| false   | true    | false       |   ✅   | traces printed.                                       |
| false   | true    | true        |   ✅   | logs printed following traces format, traces printed. |
| true    | false   | false       |   ✅   | logs printed.                                         |
| true    | false   | true        |   ✅   | logs printed.                                         |
| true    | true    | false       |   ✅   | logs printed, traces printed.                         |
| true    | true    | true        |   ✅   | logs printed, traces printed.                         |

## Testing OTel Logging
- Collector: loki
- Method: push-based with otel
- Protocol: http (loki only supports http for otel)
- Dependency: reqwest-blocking-client
- Status: ✅
- Desc: logs show up in grafana loki, traces not captured while tracing is disabled.
- Note: putting invalid endpoint: requests work normal, just no logs recorded, with traces telling not found endpoint(404).

## Testing OTel Tracing
- Collector: tempo
- Method: push-based with otel
- Dependency: reqwest-blocking-client
- Protocol: http
| capture_log | result | desc                              |
|-------------|--------|---------------------------------- |
| false       |   ✅   | traces show up, no logs captured. |
| true        |   ✅   | traces show up, logs captured.    |
- Protocol: grpc
| capture_log | result | desc                              |
|-------------|--------|---------------------------------- |
| false       |   ✅   | traces show up, no logs captured. |
| true        |   ✅   | traces show up, logs captured.    |
- Note: putting invalid endpoint: requests work normal, just no traces recorded.

## Testing Metrics
- Collector: prometheus
- Method: pull-based with metrics endpoint
- Status: ✅
- Desc: endpoint served, metrics show in dashboard

## Testing OTel Metrics
- Collector: prometheus
- Method: push-based with otel
- Protocol: http (prometheus only supports http for otel)
- Dependency: reqwest-blocking-client
- Status: ✅
- Desc: metrics show up in prometheus dashboard
- Note: putting invalid endpoint: requests work normal, just no metrics recorded, with traces telling not found endpoint(404).


