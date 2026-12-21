use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, RwLock};
use tracing::{info, warn};

#[derive(Clone, Debug, Serialize)]
pub struct TelemetryUpdate {
    pub car_id: i64,
    pub field: String,
    pub value: String,
}

#[derive(Clone)]
pub struct MqttHub {
    state: Arc<RwLock<HashMap<i64, HashMap<String, String>>>>,
    connected: Arc<AtomicBool>,
    tx: broadcast::Sender<TelemetryUpdate>,
}

impl MqttHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(512);
        Self {
            state: Arc::new(RwLock::new(HashMap::new())),
            connected: Arc::new(AtomicBool::new(false)),
            tx,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TelemetryUpdate> {
        self.tx.subscribe()
    }

    pub async fn snapshot_car(&self, car_id: i64) -> HashMap<String, String> {
        self.state
            .read()
            .await
            .get(&car_id)
            .cloned()
            .unwrap_or_default()
    }

    pub async fn snapshot_all(&self) -> HashMap<i64, HashMap<String, String>> {
        self.state.read().await.clone()
    }

    pub fn spawn(self, host: String, port: u16, namespace: String) {
        tokio::spawn(async move {
            let prefix = if namespace.is_empty() {
                "teslamate/cars/".to_string()
            } else {
                format!("teslamate/{namespace}/cars/")
            };
            let topic_filter = format!("{prefix}#");

            loop {
                let client_id = format!("teslamate-panel-{}", std::process::id());
                let mut opts = MqttOptions::new(client_id, &host, port);
                opts.set_keep_alive(Duration::from_secs(30));
                opts.set_clean_session(true);

                let (client, mut eventloop) = AsyncClient::new(opts, 256);

                loop {
                    match eventloop.poll().await {
                        Ok(Event::Incoming(Incoming::ConnAck(_))) => {
                            self.connected.store(true, Ordering::Relaxed);
                            info!("MQTT connected to {host}:{port}, subscribing to {topic_filter}");
                            if let Err(e) = client.subscribe(&topic_filter, QoS::AtMostOnce).await {
                                warn!("MQTT subscribe failed: {e}");
                            }
                        }
                        Ok(Event::Incoming(Incoming::Publish(p))) => {
                            if let Some(rest) = p.topic.strip_prefix(&prefix) {
                                if let Some((id_str, field)) = rest.split_once('/') {
                                    if let Ok(car_id) = id_str.parse::<i64>() {
                                        let val = String::from_utf8_lossy(&p.payload).to_string();
                                        {
                                            let mut map = self.state.write().await;
                                            map.entry(car_id)
                                                .or_default()
                                                .insert(field.to_string(), val.clone());
                                        }
                                        let _ = self.tx.send(TelemetryUpdate {
                                            car_id,
                                            field: field.to_string(),
                                            value: val,
                                        });
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(e) => {
                            if self.connected.swap(false, Ordering::Relaxed) {
                                warn!("MQTT disconnected ({e}), retrying in 5s...");
                            }
                            tokio::time::sleep(Duration::from_secs(5)).await;
                            break;
                        }
                    }
                }
            }
        });
    }
}
