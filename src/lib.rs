//! Elevator (VsnGamer, MIT) for Sunrise's mod API: a block that takes you to the next one of its
//! kind above or below, jumping or sneaking. A port of `ElevatorBlockBase`, `ElevatorBlockEntityBase`,
//! `ElevatorHandler`, `TeleportPacket` and `ElevatorScreen`, written against Hooks and Parts only (no mixins, no
//! `[[inject]]`).
//!
//! Where things run:
//! - the client sees a jump or sneak press over an elevator (`client_tick_post`) and names its origin and direction
//!   with the typed `elevatorid:teleport` payload (`Teleport`);
//! - the server's payload handler checks the origin and finds the destination itself, so a modified client can't go
//!   further or skip one; it charges XP and teleports;
//! - the block entity keeps the camouflage (`held_id`, as the Java mod saves it); its renderer draws it
//!   (`block_entity_submit`) and `use_item_on` sets and clears it;
//! - the options screen is the menu's client screen (`register_menu_screen`), its buttons the menu's Part
//!   (`menu_button`).

mod commands_menu;
mod config;
mod logic;
mod screen;

use mod_api::*;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

pub(crate) const PREFIX: &str = "elevatorid:elevator_";
pub(crate) const MENU: &str = "elevatorid:elevator";
pub(crate) const NET_TELEPORT: &str = "elevatorid:teleport";
pub(crate) const SOUND_TELEPORT: &str = "elevatorid:teleport";
pub(crate) const SOUND_CAMOUFLAGE: &str = "elevatorid:camouflage";
pub(crate) const COLOURS: [&str; 16] = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple",
    "blue", "brown", "green", "red", "black",
];

pub(crate) fn is_elevator(block: &str) -> bool {
    block.starts_with(PREFIX)
}

pub(crate) type Pos = [i32; 3];

/// `TeleportPacket`: the elevator the client stands on and the direction (+1 up, -1 down). The server checks the
/// origin and finds the destination itself.
#[derive(Wire)]
pub(crate) struct Teleport {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub step: i32,
}

/// The token the client sends `Teleport` with, from `register`.
pub(crate) static TELEPORT: OnceLock<ToServer<Teleport>> = OnceLock::new();

/// What both sides keep between hooks. One mod instance serves the client and the server game, so it is behind a
/// lock (the fork's rule: hooks are `&self + Send + Sync`).
#[derive(Default)]
pub(crate) struct Shared {
    /// Server: elevators camouflaged as a redstone block, which give a signal (`getSignal`), by dimension.
    pub powered: HashSet<(String, Pos)>,
    /// Server: camouflaged elevators, by dimension (for redstone wire, which asks without a world).
    pub camouflaged: HashSet<(String, Pos)>,
    /// Server: elevators whose shapes were published this session.
    pub shaped: HashSet<(String, Pos)>,
    /// Server: camouflaged elevators a neighbour changed beside, whose camouflage is fitted again at their next tick.
    pub refit: HashSet<(String, Pos)>,
    /// Client: the keys last tick (`ElevatorHandler.lastSneaking`, `lastJumping`).
    pub last_sneak: bool,
    pub last_jump: bool,
    /// Client: the sneak and jump mappings, resolved on first use.
    pub sneak_key: Option<VanillaKeyMappingRef>,
    pub jump_key: Option<VanillaKeyMappingRef>,
}

pub(crate) static STATE: Mutex<Option<Shared>> = Mutex::new(None);

pub(crate) fn with_state<T>(f: impl FnOnce(&mut Shared) -> T) -> T {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(Shared::default))
}

#[derive(Default)]
struct Mod;

/// The elevator blocks' Part: its block and block entity behaviour.
pub(crate) struct Elevator;

/// The options menu's Part: its buttons, on the server.
pub(crate) struct ElevatorMenu;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    /// `/<ns>`: the commands menu (`commands_menu.rs`), answered on the server with the player's level.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(commands_menu::command());
    }

    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        // `/<ns>` commands menu: the client's side of its channel.
        commands_menu::register_payload(r);
        let blocks: Vec<String> = COLOURS.iter().map(|c| format!("{PREFIX}{c}")).collect();
        let names: Vec<&str> = blocks.iter().map(String::as_str).collect();
        // The tick keeps the redstone-block signal and the published shapes: the server's only.
        let kind = r
            .block_entity_type("elevator")
            .blocks(&names)
            .ticker_when(|_, _, side| side == LogicalSide::Server)
            .build();
        r.block_entity_part(&kind, Elevator).expect("elevatorid:elevator is a native block entity type");
        // The options menu. A menu needs a slot: ElevatorContainer has none, so the one here is hidden, see `screen`.
        for name in &names {
            let block = r.block_key(name);
            r.block_container(
                &block,
                ModContainer { slots: 1, menu: Some(MENU.to_owned()), ..Default::default() },
            );
        }
        r.menu_part(MENU, ElevatorMenu);
        let _ = r.register_menu_screen(MENU, Arc::new(screen::create));
        let token = r.payload_handlers().registrar("1").play_to_server_typed::<Teleport>(
            PayloadId(NET_TELEPORT.into()),
            |value, cx| {
                let uuid = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                logic::from_client(host, uuid, &value);
                Ok(())
            },
        );
        let _ = TELEPORT.set(token);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        logic::client_tick(host);
    }

    fn mob_spawn_placement_check(&self, host: &dyn Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
        // ElevatorBlockBase.isValidSpawn: off, nothing spawns on an elevator; on, a camouflaged one answers as its
        // camouflage would (BlockStates::is_valid_spawn for this mob's type).
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        let on_elevator = event
            .level
            .block(host, below)
            .is_some_and(|block| block.id(host).is_some_and(is_elevator));
        if on_elevator && !logic::valid_spawn_on(host, event.level, below, event.kind, event.default_result) {
            *event.result = SpawnCheck::Fail;
        }
    }
}

#[mod_api::sunrise_part]
impl BlockPart for Elevator {
    /// `useItemOn`: `SUCCESS` on the client (the hand swings and nothing is placed), the server decides.
    fn use_item_on(&self, side: HostSide<'_>, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        match side {
            HostSide::Server(host) => logic::use_item_on(host, event.click),
            _ => Some(InteractionResult::Success),
        }
    }

    fn use_without_item(&self, side: HostSide<'_>, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        match side {
            HostSide::Server(host) => logic::use_without_item(host, event.click),
            _ => Some(InteractionResult::Success),
        }
    }

    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    /// `getSignal` / `getDirectSignal` of the camouflage: a redstone block's 15, and no direct signal.
    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let key = (event.dimension.key().id().to_owned(), [event.pos.x, event.pos.y, event.pos.z]);
        if !event.direct && with_state(|s| s.powered.contains(&key)) {
            event.signal = 15;
        }
    }

    /// `shouldRedstoneWireConnectTo`: a camouflaged elevator answers as its camouflage (a redstone block connects, the
    /// other valid camouflages give no signal and don't); one without stays a signal source, which wire connects to.
    fn should_redstone_wire_connect_to(&self, _level: &dyn LevelHost, event: &mut ShouldRedstoneWireConnectToEvent) {
        let key = (event.dimension.key().id().to_owned(), [event.pos.x, event.pos.y, event.pos.z]);
        if let Some(connected) = with_state(|s| s.camouflaged.contains(&key).then(|| s.powered.contains(&key))) {
            event.connected = connected;
        }
    }

    /// `ElevatorBlockBase.updateShape`: the camouflage follows its neighbours (a fence connects). The hook's level is
    /// read-only, so the elevator is marked and its block entity fits the camouflage at its next tick
    /// (`LevelRef::update_from_neighbour_shapes`); the elevator's own state is unchanged.
    fn update_shape(&self, _host: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let key = (event.dimension.key().id().to_owned(), [event.pos.x, event.pos.y, event.pos.z]);
        with_state(|s| {
            if s.camouflaged.contains(&key) {
                s.refit.insert(key);
            }
        });
        None
    }
}

#[mod_api::sunrise_part]
impl BlockEntityPart for Elevator {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_tick(&self, event: &mut BlockEntityTickEvent<'_>) {
        let Some((pos, camo)) = event.subject.with_view(|view| (view.position(), logic::held_text(view.nbt()))) else {
            return;
        };
        logic::tick(event.subject.host(), pos, camo.as_deref());
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        Some(event.entity.nbt().clone())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        logic::submit(host, event);
    }

}

#[mod_api::sunrise_part]
impl MenuPart for ElevatorMenu {
    /// Every id of a block's menu reaches `menu_button`, which checks its own ids, as every `clickMenuButton` reached
    /// the Java menu. Main drops a button id its menu's owner doesn't accept.
    fn menu_button_valid(&self, _host: &dyn Host, event: &mut MenuButtonValidEvent<'_>) -> Flow {
        if event.block.is_some() { Flow::Cancel } else { Flow::Continue }
    }

    /// `ElevatorContainer`'s buttons, for the player whose open menu this is (Java's `isBadClientPacket`: the open
    /// container must be this elevator's). Remove camouflage edits the live block entity first.
    fn menu_button(&self, event: &mut MenuButtonEvent<'_>) {
        let Some(pos) = event.context.pos else { return };
        let (player, id) = (event.context.player, event.context.id);
        let mut cleared = false;
        if id == logic::BUTTON_RESET {
            cleared = event
                .subject
                .with_view(|mut view| {
                    let had = logic::held_text(view.nbt()).is_some();
                    if had {
                        view.set_nbt(JavaString::from("held_id"), Some(logic::held_tag(None)));
                    }
                    had
                })
                .unwrap_or(false);
        }
        logic::menu_button(event.subject.host(), player, pos, id, cleared);
    }
}
