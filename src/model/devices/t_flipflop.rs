use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChipBundle},
    pin::{PinModel, PinModelCollection},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct TFlipFlop;

impl Device for TFlipFlop {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            TFlipFlop,
            GenericChipBundle::new(
                position,
                PinModelCollection(vec![
                    PinModel::new_input("C".into()),
                    PinModel::new_input("T".into()),
                    PinModel::new_output("Q".into()),
                ]),
                Self::device_id().into(),
            ),
        )
    }

    fn device_id() -> &'static str {
        "T-FF"
    }
}
