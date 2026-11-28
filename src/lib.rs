//! A digital logic circuit designer and simulator.
//!
//! The app is split into layers, each one may only depend on the layers listed before it:
//! [`model`] → [`simulation`] → [`view`] → [`interaction`] → [`ui`] / [`io`] / [`input`] / [`debug`]
//! → [`history`].
//!
//! [`builder`] builds circuits from code on top of the model, e.g. for tests and generated circuits.
//! [`notification`] and [`sets`] are shared by all layers.
//!
//! The binary (`main.rs`) only assembles the plugins, the integration tests in `tests/`
//! use the model, simulation and io layers headless.

pub mod assets;
pub mod builder;
pub mod camera;
pub mod debug;
pub mod history;
pub mod input;
pub mod interaction;
pub mod io;
pub mod model;
pub mod notification;
pub mod sets;
pub mod simulation;
pub mod ui;
pub mod view;
