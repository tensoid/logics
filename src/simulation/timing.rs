//! Timing analysis: how fast the clock of a circuit may run.
//!
//! Every chip (and the read of a memory) takes one tick from its inputs to its outputs, wires,
//! splitters and the pins of custom chips take none. After a clock edge the outputs of the
//! clocked parts (flip-flops, registers, counters) change and the signals ripple through the
//! chips behind them. They have to reach the inputs of the next clocked part before its next
//! clock edge, or it samples them before they are settled.
//!
//! The analysis computes, for every slot of the [`Netlist`], the tick at the end of which it is
//! settled after a clock edge at tick 0 (its *arrival*):
//!
//! - a slot without chips driving it (a switch, the clock itself) arrives at 0,
//! - the output of a chip arrives one tick after its latest input,
//! - the output of a clocked chip arrives one tick after its clock input,
//!   it does not depend on its other inputs.
//!
//! A clocked chip samples an input at its next clock edge, one period after its clock input
//! arrived: the clock period has to be at least `arrival(input) - arrival(clock)`. The largest
//! of these is the shortest possible period, the path that needs it is the *critical path*.

use bevy::{ecs::entity::EntityHashSet, prelude::*};

use crate::{
    model::{
        devices::{
            clock::Clock,
            custom_chip::{CustomChip, DeviceName, InsideChip},
            generic_chip::GenericChip,
            memory::{Matrix, Ram, Rom},
        },
        editor::Selected,
        pin::PinOf,
    },
    notification::{notify, Notification},
    simulation::{
        control::SIMULATED_TICK,
        netlist::{rebuild_netlist, Netlist},
    },
};

/// Analyzes the timing of the circuit, selects the devices of its critical path and tells
/// how long the clock period has to be.
#[derive(Message, Clone)]
pub struct AnalyzeTiming;

/// The result of the timing analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct TimingReport {
    /// The shortest clock period (in ticks) that the circuit works with. Without clocked
    /// parts it is the longest delay from an input to an output.
    pub min_period: u32,
    /// Whether the circuit has clocked parts.
    pub clocked: bool,
    /// The devices on the critical path, from where it starts to where it ends.
    /// Devices inside custom chips are given as they are, see [`TimingReport::top_level_path`].
    pub path: Vec<Entity>,
    /// The number of combinational loops (chips that feed their own inputs without a clocked
    /// part in between), their delay is unknown and they are left out.
    pub loops: usize,
}

/// A part of the circuit with a delay of one tick.
struct Element {
    device: Entity,
    /// The slots the output depends on: all inputs, or the clock of a clocked part.
    inputs: Vec<usize>,
    /// The net slots it drives.
    outputs: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    Visiting,
    Done,
}

struct Analysis<'a> {
    elements: Vec<Element>,
    /// The elements driving every slot.
    drivers: Vec<Vec<usize>>,
    /// Arrival of every slot and of every element, with the slot or element it comes from.
    slot_arrival: Vec<(u32, Option<usize>)>,
    slot_state: Vec<State>,
    element_arrival: Vec<(u32, Option<usize>)>,
    element_state: Vec<State>,
    loops: usize,
    netlist: &'a Netlist,
}

impl Analysis<'_> {
    fn slot(&mut self, slot: usize) -> u32 {
        match self.slot_state[slot] {
            State::Done => return self.slot_arrival[slot].0,
            // a loop: its delay can not be known, the edge is left out
            State::Visiting => {
                self.loops += 1;
                return 0;
            }
            State::New => {}
        }
        self.slot_state[slot] = State::Visiting;
        let mut best = (0, None);
        for i in 0..self.drivers[slot].len() {
            let element = self.drivers[slot][i];
            let arrival = self.element(element);
            if best.1.is_none() || arrival > best.0 {
                best = (arrival, Some(element));
            }
        }
        self.slot_arrival[slot] = best;
        self.slot_state[slot] = State::Done;
        best.0
    }

    fn element(&mut self, element: usize) -> u32 {
        match self.element_state[element] {
            State::Done => return self.element_arrival[element].0,
            State::Visiting => {
                self.loops += 1;
                return 0;
            }
            State::New => {}
        }
        self.element_state[element] = State::Visiting;
        let mut best = (0, None);
        for i in 0..self.elements[element].inputs.len() {
            let slot = self.elements[element].inputs[i];
            let arrival = self.slot(slot);
            if best.1.is_none() || arrival > best.0 {
                best = (arrival, Some(slot));
            }
        }
        let arrival = (best.0 + 1, best.1);
        self.element_arrival[element] = arrival;
        self.element_state[element] = State::Done;
        arrival.0
    }

    /// The devices on the path to `slot`, from where it starts.
    fn path_to(&self, slot: usize) -> Vec<Entity> {
        let mut path = Vec::new();
        let mut slot = Some(slot);
        // in a loop the path leads back to where it was, it ends there
        let mut visited = vec![false; self.elements.len()];
        while let Some(current) = slot {
            let Some(element) = self.slot_arrival[current].1 else {
                // the path starts at a part that is not simulated as chip (switch, clock)
                if let Some(device) = self.external_device(current) {
                    path.push(device);
                }
                break;
            };
            if std::mem::replace(&mut visited[element], true) {
                break;
            }
            path.push(self.elements[element].device);
            // a clocked part starts the path, its clock is not part of it
            if self.is_clocked(element) {
                break;
            }
            slot = self.element_arrival[element].1;
        }
        path.reverse();
        path
    }

    fn is_clocked(&self, element: usize) -> bool {
        element < self.netlist.chips.len() && self.netlist.chips[element].clocked.is_some()
    }

    /// The pin set from outside that drives `slot`.
    fn external_device(&self, slot: usize) -> Option<Entity> {
        self.netlist.external.iter().find_map(|(pin, slots)| {
            slots
                .range()
                .any(|drive| self.netlist.slot_drivers[slot].contains(&drive))
                .then_some(*pin)
        })
    }
}

/// Analyzes the timing of the circuit in `netlist`, see the [module documentation](self).
/// The path starts with the pin of a device set from outside if the path starts there.
pub fn analyze_timing(netlist: &Netlist) -> TimingReport {
    let slots = netlist.current.len();
    // the net slot every drive slot drives
    let mut net_of_drive = vec![usize::MAX; netlist.drive_current.len()];
    for (slot, drives) in netlist.slot_drivers.iter().enumerate() {
        for &drive in drives {
            net_of_drive[drive] = slot;
        }
    }
    let nets_of = |drives: &[usize]| -> Vec<usize> {
        drives
            .iter()
            .map(|&drive| net_of_drive[drive])
            .filter(|&slot| slot != usize::MAX)
            .collect()
    };

    // the chips first (their index is the one in the netlist), then the memory reads
    let mut elements = Vec::new();
    // (clock slot, sampled slots) of every clocked part
    let mut captures: Vec<(usize, Vec<usize>)> = Vec::new();
    for chip in &netlist.chips {
        let inputs = match &chip.clocked {
            Some((clock, sampled)) => {
                captures.push((*clock, sampled.clone()));
                vec![*clock]
            }
            None => chip.inputs.clone(),
        };
        elements.push(Element {
            device: chip.device,
            inputs,
            outputs: nets_of(&chip.outputs),
        });
    }
    for memory in &netlist.memories {
        if let Some((write_enable, clock)) = memory.write {
            let mut sampled = memory.address.clone();
            sampled.extend(&memory.data);
            sampled.push(write_enable);
            captures.push((clock, sampled));
        }
        if !memory.output.is_empty() {
            elements.push(Element {
                device: memory.device,
                inputs: memory.address.clone(),
                outputs: nets_of(&memory.output),
            });
        }
    }

    let mut drivers = vec![Vec::new(); slots];
    for (index, element) in elements.iter().enumerate() {
        for &slot in &element.outputs {
            drivers[slot].push(index);
        }
    }
    let element_count = elements.len();
    let mut analysis = Analysis {
        elements,
        drivers,
        slot_arrival: vec![(0, None); slots],
        slot_state: vec![State::New; slots],
        element_arrival: vec![(0, None); element_count],
        element_state: vec![State::New; element_count],
        loops: 0,
        netlist,
    };

    // the clocked parts: the longest time from a clock edge to a sampled input
    let mut critical: Option<(u32, usize)> = None;
    for (clock, sampled) in &captures {
        let clock_arrival = analysis.slot(*clock);
        for &slot in sampled {
            let needed = analysis.slot(slot).saturating_sub(clock_arrival);
            if critical.is_none_or(|(longest, _)| needed > longest) {
                critical = Some((needed, slot));
            }
        }
    }
    let clocked = !captures.is_empty();
    if !clocked {
        // only gates: the longest delay of any slot
        for slot in 0..slots {
            let arrival = analysis.slot(slot);
            if critical.is_none_or(|(longest, _)| arrival > longest) {
                critical = Some((arrival, slot));
            }
        }
    }

    let (min_period, path) = match critical {
        Some((period, slot)) => {
            let mut path = analysis.path_to(slot);
            // where the path ends: the clocked part sampling the slot
            if let Some(end) = end_of_path(netlist, slot) {
                path.push(end);
            }
            (period, path)
        }
        None => (0, Vec::new()),
    };
    TimingReport {
        min_period,
        clocked,
        path,
        loops: analysis.loops,
    }
}

/// The clocked part or memory that samples `slot`.
fn end_of_path(netlist: &Netlist, slot: usize) -> Option<Entity> {
    let chip = netlist.chips.iter().find_map(|chip| {
        let (_, sampled) = chip.clocked.as_ref()?;
        sampled.contains(&slot).then_some(chip.device)
    });
    chip.or_else(|| {
        netlist.memories.iter().find_map(|memory| {
            let (write_enable, _) = memory.write?;
            (memory.address.contains(&slot) || memory.data.contains(&slot) || write_enable == slot)
                .then_some(memory.device)
        })
    })
}

impl TimingReport {
    /// The devices of the path as they are placed on the board: devices inside a custom chip
    /// are replaced by the chip, devices are only listed once in a row.
    pub fn top_level_path(&self, world: &World) -> Vec<Entity> {
        let mut path: Vec<Entity> = Vec::new();
        for &entity in &self.path {
            // a pin set from outside: its device
            let mut device = world.get::<PinOf>(entity).map_or(entity, |pin| pin.0);
            while let Some(inside) = world.get::<InsideChip>(device) {
                device = inside.0;
            }
            if path.last() != Some(&device) {
                path.push(device);
            }
        }
        path
    }
}

/// What a device is called in a report: its name, or the kind of device.
pub fn device_label(world: &World, device: Entity) -> String {
    let Ok(entity) = world.get_entity(device) else {
        return "?".to_string();
    };
    if let Some(name) = entity.get::<DeviceName>() {
        return name.0.clone();
    }
    if let Some(chip) = entity.get::<CustomChip>() {
        return chip.name.clone();
    }
    if let Some(chip) = entity.get::<GenericChip>() {
        return chip.name.clone();
    }
    let kinds = [
        (entity.contains::<Ram>(), "RAM"),
        (entity.contains::<Rom>(), "ROM"),
        (entity.contains::<Matrix>(), "MATRIX"),
        (entity.contains::<Clock>(), "CLOCK"),
    ];
    kinds
        .into_iter()
        .find_map(|(is, kind)| is.then(|| kind.to_string()))
        .unwrap_or_else(|| "INPUT".to_string())
}

/// The clock period of a clock, in ticks: it toggles every half period.
pub fn clock_period_ticks(clock: &Clock) -> u32 {
    let half = clock
        .half_period()
        .as_nanos()
        .div_ceil(SIMULATED_TICK.as_nanos());
    2 * half as u32
}

/// Runs the timing analysis, selects the critical path and reports it.
pub fn handle_analyze_timing(world: &mut World) {
    if world.resource::<Netlist>().dirty {
        if let Err(error) = world.run_system_cached(rebuild_netlist) {
            error!("Could not build the netlist: {error}");
            return;
        }
    }
    let report = analyze_timing(world.resource::<Netlist>());
    let path = report.top_level_path(world);

    // select the path to show it
    let selected: Vec<Entity> = world
        .query_filtered::<Entity, With<Selected>>()
        .iter(world)
        .collect();
    for entity in selected {
        world.entity_mut(entity).remove::<Selected>();
    }
    let path_set: EntityHashSet = path.iter().copied().collect();
    for &device in &path_set {
        if let Ok(mut entity) = world.get_entity_mut(device) {
            entity.insert(Selected);
        }
    }

    let labels: Vec<String> = path
        .iter()
        .map(|&device| device_label(world, device))
        .collect();
    let mut text = match report.clocked {
        true => format!(
            "Critical path: {} ticks, {}",
            report.min_period,
            labels.join(" > ")
        ),
        false => format!(
            "Longest delay: {} ticks, {}",
            report.min_period,
            labels.join(" > ")
        ),
    };
    let periods: Vec<u32> = world
        .query::<&Clock>()
        .iter(world)
        .map(clock_period_ticks)
        .collect();
    if let Some(&period) = periods.iter().min() {
        match period >= report.min_period {
            true => text.push_str(&format!(". The clock period of {period} ticks is enough")),
            false => text.push_str(&format!(
                ". The clock period of {period} ticks is too short, it needs {}",
                report.min_period
            )),
        }
    }
    if report.loops > 0 {
        text.push_str(". Loops without a clocked part were left out");
    }
    notify(world, Notification::info(text));
}
