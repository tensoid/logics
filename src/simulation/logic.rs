//! Evaluation of builtin chips.

use bevy::prelude::*;

use crate::model::{devices::generic_chip::GenericChip, pin::PinModelCollection, signal::Signal};

//TODO: cleanup maybe?
/// Evaluates all builtin chips and updates their models accordingly.
pub fn evaluate_builtin_chips(
    mut q_builtin_chip_models: Query<(&GenericChip, &mut PinModelCollection)>,
) {
    for (builtin_chip, mut pin_model_collection) in q_builtin_chip_models.iter_mut() {
        match builtin_chip.name.as_str() {
            "AND-2" => {
                let next_signal = match (
                    pin_model_collection["A"].signal_state.get_signal(),
                    pin_model_collection["B"].signal_state.get_signal(),
                ) {
                    (Signal::Conflict, _) | (_, Signal::Conflict) => Signal::Conflict,
                    (Signal::High, Signal::High) => Signal::High,
                    _ => Signal::Low,
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "NAND-2" => {
                let next_signal = match (
                    pin_model_collection["A"].signal_state.get_signal(),
                    pin_model_collection["B"].signal_state.get_signal(),
                ) {
                    (Signal::Conflict, _) | (_, Signal::Conflict) => Signal::Conflict,
                    (Signal::High, Signal::High) => Signal::Low,
                    _ => Signal::High,
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "OR-2" => {
                let next_signal = match (
                    pin_model_collection["A"].signal_state.get_signal(),
                    pin_model_collection["B"].signal_state.get_signal(),
                ) {
                    (Signal::Conflict, _) | (_, Signal::Conflict) => Signal::Conflict,
                    (Signal::Low, Signal::Low) => Signal::Low,
                    _ => Signal::High,
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "NOT" => {
                let current_signal = pin_model_collection["A"].signal_state.get_signal().clone();
                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(current_signal.negate());
            }
            "XOR-2" => {
                let next_signal = match (
                    pin_model_collection["A"].signal_state.get_signal(),
                    pin_model_collection["B"].signal_state.get_signal(),
                ) {
                    (Signal::Conflict, _) | (_, Signal::Conflict) => Signal::Conflict,
                    (Signal::Low, Signal::High) => Signal::High,
                    (Signal::High, Signal::Low) => Signal::High,
                    _ => Signal::Low,
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "JK-FF" => {
                // High-Edge triggered
                if *pin_model_collection["C"].signal_state.get_previous_signal() != Signal::Low
                    || *pin_model_collection["C"].signal_state.get_signal() != Signal::High
                {
                    continue;
                }

                let current_output_signal =
                    pin_model_collection["Q"].signal_state.get_signal().clone();

                let next_signal = match (
                    pin_model_collection["J"].signal_state.get_signal(),
                    pin_model_collection["K"].signal_state.get_signal(),
                ) {
                    (Signal::Conflict, _) | (_, Signal::Conflict) => Signal::Conflict,
                    (Signal::Low, Signal::Low) => current_output_signal,
                    (Signal::Low, Signal::High) => Signal::Low,
                    (Signal::High, Signal::Low) => Signal::High,
                    (Signal::High, Signal::High) => current_output_signal.negate(),
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "D-FF" => {
                // High-Edge triggered
                if *pin_model_collection["C"].signal_state.get_previous_signal() != Signal::Low
                    || *pin_model_collection["C"].signal_state.get_signal() != Signal::High
                {
                    continue;
                }

                let next_signal = pin_model_collection["D"].signal_state.get_signal().clone();

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            "T-FF" => {
                // High-Edge triggered
                if *pin_model_collection["C"].signal_state.get_previous_signal() != Signal::Low
                    || *pin_model_collection["C"].signal_state.get_signal() != Signal::High
                {
                    continue;
                }

                let current_output_signal =
                    pin_model_collection["Q"].signal_state.get_signal().clone();

                let next_signal = match pin_model_collection["T"].signal_state.get_signal() {
                    Signal::Conflict => Signal::Conflict,
                    Signal::Low => current_output_signal,
                    Signal::High => current_output_signal.negate(),
                };

                pin_model_collection["Q"]
                    .signal_state
                    .set_signal(next_signal);
            }
            _ => panic!(
                "Tried to evaluate unknown BuiltinChip: {}",
                builtin_chip.name
            ),
        }
    }
}
