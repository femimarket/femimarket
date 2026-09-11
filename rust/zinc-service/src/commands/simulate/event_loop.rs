use chrono::{DateTime, Utc};
use cqrs_es::event_sink::EventSink;
use cqrs_es::{Aggregate, DomainEvent};
use serde::*;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SchedulerEvent {
    CarersFreed {
        carers: Vec<Uuid>,
    },
    ShiftAssigned {
        carers: Vec<Uuid>,
        end_time: DateTime<Utc>,
    },
    CarersBlacklisted {
        carers: Vec<Uuid>,
    },
}

impl DomainEvent for SchedulerEvent {
    fn event_type(&self) -> String {
        match self {
            SchedulerEvent::CarersFreed { .. } => "CarersFreed".to_string(),
            SchedulerEvent::ShiftAssigned { .. } => "ShiftAssigned".to_string(),
            SchedulerEvent::CarersBlacklisted { .. } => "CarersBlacklisted".to_string(),
        }
    }

    fn event_version(&self) -> String {
        "1.0".to_string()
    }
}

pub enum SchedulerCommand {
    ReclaimFreed {
        current_time: DateTime<Utc>,
    },
    ProcessShiftResult {
        required_cap: usize,
        assigned: Vec<Uuid>,
        end_time: DateTime<Utc>,
    },
}

pub struct CommandService;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct SchedulerAggregate {
    pub available: HashSet<Uuid>,
    pub busy: Vec<(Uuid, DateTime<Utc>)>,
}

impl Aggregate for SchedulerAggregate {
    const TYPE: &'static str = "scheduler";
    type Command = SchedulerCommand;
    type Event = SchedulerEvent;
    type Error = std::convert::Infallible;
    type Services = ();

    async fn handle(
        &mut self,
        command: Self::Command,
        _services: &Self::Services,
        sink: &EventSink<Self>,
    ) -> Result<(), Self::Error> {
        match command {
            SchedulerCommand::ReclaimFreed { current_time } => {
                let freed: Vec<Uuid> = self
                    .busy
                    .iter()
                    .filter(|(_, free_at)| *free_at <= current_time)
                    .map(|(carer, _)| *carer)
                    .collect();

                if !freed.is_empty() {
                    sink.write(SchedulerEvent::CarersFreed { carers: freed }, self)
                        .await;
                }
            }

            SchedulerCommand::ProcessShiftResult {
                required_cap,
                assigned,
                end_time,
            } => {
                let actual = assigned.len();
                if actual > 0 && actual < required_cap {
                    sink.write(SchedulerEvent::CarersBlacklisted { carers: assigned }, self)
                        .await;
                } else if actual == required_cap {
                    sink.write(
                        SchedulerEvent::ShiftAssigned {
                            carers: assigned,
                            end_time,
                        },
                        self,
                    )
                    .await;
                }
            }
        }
        Ok(())
    }

    fn apply(&mut self, event: Self::Event) {
        match event {
            SchedulerEvent::CarersFreed { carers } => {
                self.busy.retain(|(carer, _)| !carers.contains(carer));
                self.available.extend(carers);
            }
            SchedulerEvent::ShiftAssigned { carers, end_time } => {
                self.available.retain(|carer| !carers.contains(carer));
                self.busy
                    .extend(carers.into_iter().map(|carer| (carer, end_time)));
            }
            SchedulerEvent::CarersBlacklisted { carers } => {
                self.available.retain(|carer| !carers.contains(carer));
            }
        }
    }
}
