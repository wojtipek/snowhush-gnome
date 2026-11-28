import Clutter from 'gi://Clutter';
import Meta from 'gi://Meta';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as WorkspaceAnimation from 'resource:///org/gnome/shell/ui/workspaceAnimation.js';
import {Extension, InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';

import {Engine} from './engine.js';
import {Scout} from './scout.js';
import {SnowIndicator, activeModes} from './indicator.js';
import {Backdrop} from './wallpaper.js';
import {_, currentLanguage, setLanguage} from './i18n.js';
import {fightText, NOTICES} from './fight.js';

const OLD_SNOWFALL = {off: 0, light: 25, steady: 50, heavy: 75, variable: 50};

export default class SnowhushExtension extends Extension {
    enable() {
        this._settings = this.getSettings();
        const old = this._settings.get_user_value('snowfall');
        if (old !== null) {
            this._settings.set_int('intensity', OLD_SNOWFALL[old.unpack()] ?? 50);
            this._settings.reset('snowfall');
        }
        const accumulate = this._settings.get_user_value('accumulate');
        if (accumulate !== null) {
            this._settings.set_boolean('ground', accumulate.unpack());
            if (!accumulate.unpack())
                this._settings.set_boolean('snow-on-windows', false);
            this._settings.reset('accumulate');
        }
        this._engine = new Engine(`${this.path}/bin/snowhush-engine`, () => this._onEngineStarted());
        this._engine.onLine = line => this._engineSaid(line);
        this._backdrop = new Backdrop(command => {
            this._engine?.send(command);
            this._syncFight();
        });
        this._scout = new Scout(this._engine);
        this._watchWorkspaceAnimation();
        this._indicator = new SnowIndicator(this._settings, () => this._clearSnow(), () => this.openPreferences(), this.path, {
            invite: () => this._engine.send('fight invite'),
            join: () => this._joinFight(),
            leave: () => this._engine.send('fight leave'),
        });
        Main.panel.statusArea.quickSettings.addExternalIndicator(this._indicator);

        this._settings.connectObject('changed', (_settings, key) => this._settingChanged(key), this);
        this._engine.setBehindWindows(this._settings.get_boolean('behind-windows'));
        this._scout.setSnowOnWindows(!this._settings.get_boolean('behind-windows'));
        if (this._settings.get_boolean('enabled'))
            this._startSnow();
    }

    disable() {
        this._settings?.disconnectObject(this);
        global.stage.disconnectObject(this);
        this._clicks = false;
        if (this._noticeTimeout)
            clearTimeout(this._noticeTimeout);
        this._noticeTimeout = null;
        this._backdrop?.destroy();
        this._backdrop = null;
        this._injections?.clear();
        this._injections = null;
        this._stopSnow();
        this._engine?.destroy();
        this._engine = null;
        this._scout = null;
        this._indicator?.destroy();
        this._indicator = null;
        this._settings = null;
    }

    _watchWorkspaceAnimation() {
        const controller = WorkspaceAnimation.WorkspaceAnimationController?.prototype;
        if (!controller?._prepareWorkspaceSwitch || !controller?._finishWorkspaceSwitch)
            return;
        this._injections = new InjectionManager();
        const scout = () => this._scout;
        this._injections.overrideMethod(controller, '_prepareWorkspaceSwitch', original => function (...args) {
            const result = original.apply(this, args);
            scout()?.setSwitching(true);
            return result;
        });
        this._injections.overrideMethod(controller, '_finishWorkspaceSwitch', original => function (...args) {
            const result = original.apply(this, args);
            scout()?.setSwitching(false);
            return result;
        });
    }

    _clearSnow() {
        if (!this._running)
            return;
        const calm = !St.Settings.get().enable_animations;
        this._engine.send(`clear ${calm ? 1 : 0}`);
    }

    _overWindows() {
        return this._settings.get_boolean('over-windows') && !this._settings.get_boolean('behind-windows');
    }

    _snowOnWindows() {
        return this._settings.get_boolean('snow-on-windows') && !this._settings.get_boolean('behind-windows');
    }

    _startSnow() {
        if (this._running)
            return;
        this._running = true;
        this._engine.start();
        this._syncScout();
        this._syncFight();
    }

    _syncScout() {
        const want = !!this._running;
        if (want === !!this._scoutRunning)
            return;
        this._scoutRunning = want;
        if (want)
            this._scout.start();
        else
            this._scout.stop();
    }

    _stopSnow() {
        if (!this._running)
            return;
        this._running = false;
        this._syncScout();
        this._engine.stop();
        this._fight = null;
        this._syncFight();
    }

    _onEngineStarted() {
        const s = this._settings;
        this._engine.send(`set intensity ${s.get_int('intensity') / 100}`);
        this._engine.send(`set opacity ${s.get_int('opacity') / 100}`);
        this._engine.send(`set ground ${s.get_boolean('ground') ? 1 : 0}`);
        this._engine.send(`set melt ${s.get_boolean('melt') ? 1 : 0}`);
        this._engine.send(`set snow-on-windows ${this._snowOnWindows() ? 1 : 0}`);
        this._engine.send(`set over-windows ${this._overWindows() ? 1 : 0}`);
        for (const key of ['idle-slowdown', 'rest-when-hidden', 'battery-slowdown'])
            this._engine.send(`set ${key} ${s.get_boolean(key) ? 1 : 0}`);
        this._engine.send(`set sharp ${s.get_boolean('sharp') ? 1 : 0}`);
        this._engine.send(`set calm-fps ${s.get_int('calm-fps')}`);
        this._engine.send(`set halloween ${s.get_string('halloween-days')}`);
        this._engine.send(`set new-year ${s.get_string('new-year-days')}`);
        this._sendLanguage();
        this._engine.send(`set fight-throws ${s.get_int('fight-throws')}`);
        this._engine.send(`set picture-level ${s.get_int('picture-level')}`);
        this._engine.send(`set wallpaper ${s.get_boolean('wallpaper') ? 1 : 0}`);
        this._engine.send(`set depth ${s.get_boolean('depth') ? 1 : 0}`);
        this._engine.send(this._backdrop.command());
        this._modes = activeModes(s).join(',');
        this._engine.send(`set mode ${this._modes}`);
        if (this._running && this._scoutRunning)
            this._scout.sendAll();
    }

    _sendLanguage() {
        setLanguage(this._settings.get_string('language'));
        this._engine.send(`set language ${currentLanguage()}`);
        this._engine.send(`set hint ${_('Kliknij bałwana, żeby rzucić w niego śnieżką')}`);
    }

    _fightAvailable() {
        return !!this._running && this._settings.get_boolean('depth') && this._backdrop?.path() !== null;
    }

    _syncFight() {
        if (!this._indicator || !this._settings)
            return;
        const available = this._fightAvailable();
        this._indicator.setFight(available, this._fight?.hosting ?? false, this._fight?.inside ?? false,
            this._notice ?? fightText(this._fight?.status ?? []));
        if (available === !!this._clicks)
            return;
        this._clicks = available;
        if (available)
            global.stage.connectObject('captured-event', (_stage, event) => this._captured(event), this);
        else
            global.stage.disconnectObject(this);
    }

    _captured(event) {
        if (event.type() !== Clutter.EventType.BUTTON_PRESS || event.get_button() !== Clutter.BUTTON_PRIMARY)
            return Clutter.EVENT_PROPAGATE;
        const [x, y] = event.get_coords();
        let actor = global.stage.get_event_actor?.(event) ?? global.stage.get_actor_at_pos(Clutter.PickMode.REACTIVE, x, y);
        while (actor && !(actor instanceof Meta.WindowActor))
            actor = actor.get_parent();
        if (actor && this._engine.isPicture(actor.meta_window))
            this._engine.send(`click ${Math.round(x)} ${Math.round(y)}`);
        return Clutter.EVENT_PROPAGATE;
    }

    _joinFight() {
        St.Clipboard.get_default().get_text(St.ClipboardType.CLIPBOARD, (_clipboard, text) => {
            const link = (text ?? '').replace(/\s+/g, ' ').trim();
            this._engine?.send(`fight join ${link}`);
        });
    }

    _engineSaid(line) {
        if (!this._settings)
            return;
        if (line.startsWith('fight\t')) {
            const [, hosting, inside, ...status] = line.split('\t');
            this._fight = {hosting: hosting === '1', inside: inside === '1', status};
            this._syncFight();
            return;
        }
        const space = line.indexOf(' ');
        const [kind, rest] = space < 0 ? [line, ''] : [line.slice(0, space), line.slice(space + 1)];
        switch (kind) {
        case 'copy':
            St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, rest);
            break;
        case 'say':
            if (NOTICES[rest]) {
                this._notice = _(NOTICES[rest]);
                this._syncFight();
                if (this._noticeTimeout)
                    clearTimeout(this._noticeTimeout);
                this._noticeTimeout = setTimeout(() => {
                    this._noticeTimeout = null;
                    this._notice = null;
                    this._syncFight();
                }, 3000);
            }
            break;
        case 'picture-level':
        case 'fight-throws': {
            const value = Number(rest);
            if (Number.isFinite(value) && this._settings.get_int(kind) !== value)
                this._settings.set_int(kind, value);
            break;
        }
        }
    }

    _settingChanged(key) {
        const s = this._settings;
        switch (key) {
        case 'enabled':
            if (s.get_boolean('enabled'))
                this._startSnow();
            else
                this._stopSnow();
            break;
        case 'intensity':
            this._engine.send(`set intensity ${s.get_int('intensity') / 100}`);
            break;
        case 'opacity':
            this._engine.send(`set opacity ${s.get_int('opacity') / 100}`);
            break;
        case 'mode':
        case 'mixed':
        case 'mix': {
            const modes = activeModes(s).join(',');
            if (modes === this._modes)
                break;
            this._modes = modes;
            const calm = !St.Settings.get().enable_animations;
            this._engine.send(`mode ${modes} ${calm ? 1 : 0}`);
            break;
        }
        case 'halloween-days':
            this._engine.send(`set halloween ${s.get_string('halloween-days')}`);
            break;
        case 'new-year-days':
            this._engine.send(`set new-year ${s.get_string('new-year-days')}`);
            break;
        case 'wallpaper':
        case 'depth':
            this._engine.send(`set ${key} ${s.get_boolean(key) ? 1 : 0}`);
            this._syncFight();
            break;
        case 'language':
            this._sendLanguage();
            this._syncFight();
            break;
        case 'calm-fps':
            this._engine.send(`set calm-fps ${s.get_int('calm-fps')}`);
            break;
        case 'ground':
        case 'melt':
        case 'sharp':
        case 'idle-slowdown':
        case 'rest-when-hidden':
        case 'battery-slowdown':
            this._engine.send(`set ${key} ${s.get_boolean(key) ? 1 : 0}`);
            break;
        case 'over-windows':
        case 'snow-on-windows':
        case 'behind-windows':
            this._engine.send(`set over-windows ${this._overWindows() ? 1 : 0}`);
            this._engine.setBehindWindows(s.get_boolean('behind-windows'));
            this._engine.send(`set snow-on-windows ${this._snowOnWindows() ? 1 : 0}`);
            this._scout.setSnowOnWindows(!s.get_boolean('behind-windows'));
            break;
        }
    }
}
