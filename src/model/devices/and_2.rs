use bevy::prelude::*;

use crate::model::{
    devices::{device::Device, generic_chip::GenericChipBundle},
    pin::{PinModel, PinModelCollection},
    position::Position,
};

#[derive(Component, Reflect, Clone)]
#[type_path = "logics"]
#[reflect(Component)]
pub struct And2;

impl Device for And2 {
    fn create_bundle(position: Position) -> impl Bundle {
        (
            And2,
            GenericChipBundle::new(
                position,
                PinModelCollection(vec![
                    PinModel::new_input("B".into()),
                    PinModel::new_input("A".into()),
                    PinModel::new_output("Q".into()),
                ]),
                Self::device_id().into(),
            ),
        )
    }

    fn device_id() -> &'static str {
        "AND-2"
    }
}
