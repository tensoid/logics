use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChipBundle},
    pin::{PinModel, PinModelCollection},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct DFlipFlop;

impl Device for DFlipFlop {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            DFlipFlop,
            GenericChipBundle::new(
                position,
                PinModelCollection(vec![
                    PinModel::new_input("C".into()),
                    PinModel::new_input("D".into()),
                    PinModel::new_output("Q".into()),
                ]),
                Self::device_id().into(),
            ),
        )
    }

    fn device_id() -> &'static str {
        "D-FF"
    }
}
