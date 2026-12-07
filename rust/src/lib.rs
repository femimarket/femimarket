#![recursion_limit = "256"]

#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod asset;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod care;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod care_work_job;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod chat;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod commands;
#[allow(dead_code)]
#[allow(clippy::all, clippy::cognitive_complexity)]
mod conf;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod core;
#[allow(async_fn_in_trait)]
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod db_service;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod file;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod geo;
pub mod homecare_user;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod graph;
#[allow(async_fn_in_trait)]
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod id_service;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod locale;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod log;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod music;
pub mod music_songs;
pub mod lyrics;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod payment;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod rota;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod solver_service;
pub mod splash;
pub mod stories;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod splash_homecare;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod timesheet;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod ui;
#[allow(clippy::all, clippy::cognitive_complexity)]
pub mod user;
