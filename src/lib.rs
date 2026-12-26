//! Seed Map : carte des biomes et des structures de la seed, en jeu (touche U).
//! Cote hote : repond a la demande de seed du proprietaire du monde (ou d'un operateur).
//! Cote client : calcule la carte par petites tranches et la dessine.
mod end;
mod engine;
mod map;
mod structures;
mod text;
mod ui;
mod worldgen;

use mod_api::{self, ClientHost, ClientModifiers, ClientPlayerLoggingOutEvent, ClientTickPostEvent, Dist, Flow, Hooks, IPayloadContext,
    IPayloadHandler, KeyConflictContext, KeyRegistration, PayloadBytes, PayloadHandleError, PayloadId, PlayerLoggedInEvent,
    RegistrationContext, Registrar, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ServerHost, ServerStoppedEvent};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

pub const MOD_ID: &str = "seed_map";
const CHANNEL: &str = "seed_map:seed";

fn channel() -> PayloadId {
    PayloadId(CHANNEL.to_string())
}

/// L'hote peut appeler un hook depuis un autre : un verrou bloquant tournerait jusqu'a ce que
/// Horizon arrete le mod. Un hook imbrique passe donc son tour.
fn lock<T>(m: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    match m.try_lock() {
        Ok(g) => Some(g),
        Err(TryLockError::Poisoned(p)) => Some(p.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

#[derive(Default)]
struct Mod {
    ui: Arc<Mutex<ui::Ui>>,
    /// Premier joueur entre dans le monde integre : son proprietaire.
    owner: Arc<Mutex<Option<u128>>>,
}

/// Cote hote : donne la seed au proprietaire du monde ou a un operateur (comme /seed), a personne d'autre.
struct GiveSeed(Arc<Mutex<Option<u128>>>);

impl IPayloadHandler for GiveSeed {
    fn handle(&self, _payload: PayloadBytes, ctx: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        let Ok(player) = ctx.player() else { return Ok(()) };
        let owner = lock(&self.0).and_then(|o| *o);
        let Ok(host) = ctx.server_host() else { return Ok(()) };
        let uuid = player.uuid();
        let allowed = (owner.is_some() && owner == Some(uuid)) || player.permission_level(&*host).unwrap_or(0) >= 2;
        let seed = player.entity().level(&*host).and_then(|l| l.seed(&*host));
        if let (true, Some(seed)) = (allowed, seed) {
            let _ = ctx.reply(&channel(), PayloadBytes(seed.to_le_bytes().to_vec().into()));
        }
        Ok(())
    }
}

/// Cote client : recoit la seed.
struct TakeSeed(Arc<Mutex<ui::Ui>>);

impl IPayloadHandler for TakeSeed {
    fn handle(&self, payload: PayloadBytes, _ctx: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let (Some(mut ui), Ok(b)) = (lock(&self.0), <[u8; 8]>::try_from(&payload.0[..])) {
            ui.host_seed = Some(i64::from_le_bytes(b));
        }
        Ok(())
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.register_key_mapping(
            // U : libre dans le jeu, et a la meme place sur AZERTY et QWERTY
            KeyRegistration::new("open", "key.keyboard.u")
                .label("Seed Map")
                .modifiers(ClientModifiers::default())
                .category("Seed Map")
                .context(KeyConflictContext::InGame),
        );
        r.payload_handlers().registrar("1").optional().play_bidirectional(
            channel(),
            Arc::new(GiveSeed(self.owner.clone())),
            Some(Arc::new(TakeSeed(self.ui.clone()))),
        );
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if host.dist() != Dist::Client {
            return;
        }
        if let Some(mut o) = lock(&self.owner) {
            o.get_or_insert(event.player);
        }
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppedEvent) {
        if let Some(mut o) = lock(&self.owner) {
            *o = None;
        }
    }

    fn client_player_logging_out(&self, _host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingOutEvent) {
        if let Some(mut ui) = lock(&self.ui) {
            ui.leave();
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if let Some(mut ui) = lock(&self.ui) {
            ui.tick(host, &channel());
        }
    }

    fn input_key(&self, _host: &mut dyn ClientHost, event: &mut mod_api::InputKeyEvent<'_>) {
        if event.action == mod_api::KeyAction::Press {
            if let Some(mut ui) = lock(&self.ui) {
                ui.pressed(event.key);
            }
        }
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
        if event.gui_hidden || host.mod_screen() == Some(MOD_ID) {
            return;
        }
        if let Some(ui) = lock(&self.ui) {
            ui.draw_guide(host, &mut *event.batch);
        }
    }

    fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.release(host, event.button);
        }
        Flow::Cancel
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.render(host, &mut *event.draw, event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.click(host, event.screen.mouse, event.button);
        }
        Flow::Cancel
    }

    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.drag(event.delta);
        }
        Flow::Cancel
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.wheel(event.screen.mouse, event.scroll[1]);
        }
        Flow::Cancel
    }

    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        if let Some(mut ui) = lock(&self.ui) {
            ui.typed(event.c);
        }
        Flow::Cancel
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let used = lock(&self.ui).is_some_and(|mut ui| ui.key(host, event.key, event.repeat));
        if used { Flow::Cancel } else { Flow::Continue }
    }
}
