import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Clutter from 'gi://Clutter';
import Meta from 'gi://Meta';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const PIPE_ATOMIC = 4096;
const TITLE_PATTERN = /^snowhush-overlay-(\d+)$/;
const PICTURE_PATTERN = /^snowhush-wallpaper-(\d+)$/;
const STICKER_PATTERN = /^snowhush-drift-(\d+):(-?\d+),(-?\d+)$/;
const APP_ID = 'org.snowhush.Overlay';
const LATEST_ONLY = new Set(['monitors', 'windows', 'elsewhere', 'cursor', 'covered', 'power']);
const MAX_RESTARTS = 5;
const MAX_CORRECTIONS = 5;
const CORRECTION_WINDOW_US = 2 * 1000 * 1000;

function log(message) {
    console.log(`snowhush-gnome: ${message}`);
}

export function groundArea(index) {
    const area = Main.layoutManager.getWorkAreaForMonitor(index);
    const monitor = Main.layoutManager.monitors[index];
    const bottom = Math.max(monitor.y + monitor.height, area.y + area.height);
    return {x: area.x, y: area.y, width: area.width, height: bottom - area.y, shelf: bottom - area.y - area.height};
}

export class Engine {
    constructor(binaryPath, onStarted) {
        this._binaryPath = binaryPath;
        this._onStarted = onStarted;
        this._queue = [];
        this._writing = false;
        this._overlays = new Map();
        this._pictures = new Map();
        this._stickers = new Map();
        this._mirrors = new Map();
        this.onLine = null;
        this._windowSignals = new Map();
        this._behindWindows = false;
        this._restarts = [];
        this._stopping = false;
        this._encoder = new TextEncoder();

        global.display.connectObject(
            'window-created', (_display, window) => this._windowCreated(window),
            'workareas-changed', () => this._positionAll(),
            this);
        Main.layoutManager.connectObject('monitors-changed', () => this._positionAll(), this);
    }

    start() {
        this._stopping = false;
        this._spawn();
    }

    stop() {
        this._stopping = true;
        this._kill();
    }

    destroy() {
        this.stop();
        global.display.disconnectObject(this);
        Main.layoutManager.disconnectObject(this);
        for (const window of [...this._windowSignals.keys()])
            this._forgetWindow(window);
        this._dropMirrors();
    }

    get running() {
        return this._process !== null && this._process !== undefined;
    }

    isOverlay(window) {
        return this._overlays.has(window) || this._pictures.has(window) || this._looksLikeOverlay(window);
    }

    isPicture(window) {
        return this._pictures.has(window);
    }

    setBehindWindows(behind) {
        if (behind === this._behindWindows)
            return;
        this._behindWindows = behind;
        for (const window of this._overlays.keys())
            this._applyType(window);
        for (const window of this._pictures.keys()) {
            try {
                window.lower();
            } catch {}
        }
    }

    send(line) {
        if (!this._stdin)
            return;
        const kind = line.split(' ', 1)[0];
        if (LATEST_ONLY.has(kind))
            this._queue = this._queue.filter(entry => entry.kind !== kind);
        this._queue.push({kind, line});
        this._flush();
    }

    _spawn() {
        if (this._process)
            return;
        const argv = [this._binaryPath];
        const launcher = new Gio.SubprocessLauncher({
            flags: Gio.SubprocessFlags.STDIN_PIPE | Gio.SubprocessFlags.STDOUT_PIPE,
        });
        launcher.setenv('RUST_BACKTRACE', '1', true);
        try {
            if (Meta.WaylandClient?.new_subprocess) {
                this._client = Meta.WaylandClient.new_subprocess(global.context, launcher, argv);
                this._process = this._client.get_subprocess();
            } else if (Meta.WaylandClient?.new) {
                this._client = Meta.WaylandClient.new(global.context, launcher);
                this._process = this._client.spawnv(global.display, argv);
            } else {
                this._client = null;
                this._process = launcher.spawnv(argv);
            }
        } catch (error) {
            log(`nie można uruchomić silnika (${this._binaryPath}): ${error.message}`);
            this._process = null;
            this._client = null;
            return;
        }
        log(`silnik uruchomiony (pid ${this._process.get_identifier()})`);
        this._stdin = this._process.get_stdin_pipe();
        this._queue = [];
        this._writing = false;
        this._readOutput(this._process);
        const process = this._process;
        process.wait_async(null, (_proc, result) => {
            try {
                process.wait_finish(result);
            } catch {}
            if (process !== this._process)
                return;
            const status = process.get_if_exited() ? `kod ${process.get_exit_status()}` : 'przerwany sygnałem';
            log(`silnik zakończył pracę (${status})`);
            this._process = null;
            this._client = null;
            this._stdin = null;
            this._overlays.clear();
            this._pictures.clear();
            this._dropStickers();
            this._dropMirrors();
            if (!this._stopping)
                this._scheduleRestart();
        });
        for (const actor of global.get_window_actors())
            this._windowCreated(actor.meta_window);
        this._onStarted();
    }

    _readOutput(process) {
        const stream = new Gio.DataInputStream({base_stream: process.get_stdout_pipe(), close_base_stream: true});
        const readLine = () => {
            stream.read_line_async(GLib.PRIORITY_LOW, null, (_stream, result) => {
                let line = null;
                try {
                    [line] = stream.read_line_finish_utf8(result);
                } catch {
                    return;
                }
                if (line === null)
                    return;
                if (line === 'ready')
                    log('silnik gotowy');
                else
                    this.onLine?.(line);
                readLine();
            });
        };
        readLine();
    }

    _scheduleRestart() {
        const now = GLib.get_monotonic_time();
        this._restarts = this._restarts.filter(time => now - time < 60 * 1e6);
        if (this._restarts.length >= MAX_RESTARTS) {
            log('silnik pada zbyt często – nie uruchamiam go ponownie (szczegóły: journalctl --user -b | grep snowhush)');
            return;
        }
        this._restarts.push(now);
        this._restartSource = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 2, () => {
            this._restartSource = 0;
            if (!this._stopping)
                this._spawn();
            return GLib.SOURCE_REMOVE;
        });
    }

    _kill() {
        if (this._restartSource) {
            GLib.source_remove(this._restartSource);
            this._restartSource = 0;
        }
        const process = this._process;
        if (!process)
            return;
        this._process = null;
        this._client = null;
        this._overlays.clear();
        const stdin = this._stdin;
        this._stdin = null;
        this._queue = [];
        stdin?.close_async(GLib.PRIORITY_DEFAULT, null, (_stream, result) => {
            try {
                stdin.close_finish(result);
            } catch {}
        });
        GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 2, () => {
            try {
                process.force_exit();
            } catch {}
            return GLib.SOURCE_REMOVE;
        });
    }

    _flush() {
        if (this._writing || !this._stdin || this._queue.length === 0)
            return;
        const text = `${this._queue.map(entry => entry.line).join('\n')}\n`;
        this._queue = [];
        const stdin = this._stdin;
        let data = this._encoder.encode(text);
        if (data.length <= PIPE_ATOMIC && stdin.can_poll?.() && stdin.is_writable()) {
            try {
                data = data.subarray(stdin.write_nonblocking(data, null));
            } catch (error) {
                if (!error.matches?.(Gio.IOErrorEnum, Gio.IOErrorEnum.WOULD_BLOCK)) {
                    log(`błąd zapisu do silnika: ${error.message}`);
                    return;
                }
            }
            if (data.length === 0)
                return;
        }
        this._writing = true;
        this._write(stdin, data);
    }

    _write(stdin, data) {
        stdin.write_bytes_async(new GLib.Bytes(data), GLib.PRIORITY_DEFAULT, null, (_stream, result) => {
            let written = 0;
            try {
                written = stdin.write_bytes_finish(result);
            } catch (error) {
                if (stdin === this._stdin)
                    log(`błąd zapisu do silnika: ${error.message}`);
                this._writing = false;
                return;
            }
            if (stdin !== this._stdin) {
                this._writing = false;
                return;
            }
            if (written < data.length) {
                this._write(stdin, data.subarray(written));
                return;
            }
            this._writing = false;
            this._flush();
        });
    }

    _looksLikeOverlay(window) {
        if (!this._process || !window)
            return false;
        try {
            if (this._client?.owns_window)
                return this._client.owns_window(window);
        } catch {}
        const pid = Number(this._process.get_identifier());
        return window.get_pid() === pid && window.get_wm_class() === APP_ID;
    }

    _windowCreated(window) {
        if (!window || this._overlays.has(window) || !this._looksLikeOverlay(window))
            return;
        this._overlays.set(window, -1);
        this._applyType(window);
        try {
            window.stick();
        } catch {}
        const signals = [
            window.connect('notify::title', () => this._readIndex(window)),
            window.connect('shown', () => this._position(window)),
            window.connect('size-changed', () => this._correct(window)),
            window.connect('position-changed', () => this._correct(window)),
            window.connect('unmanaged', () => this._forgetWindow(window)),
        ];
        this._windowSignals.set(window, signals);
        this._readIndex(window);
    }

    _forgetWindow(window) {
        const signals = this._windowSignals.get(window) ?? [];
        for (const id of signals) {
            try {
                window.disconnect(id);
            } catch {}
        }
        this._windowSignals.delete(window);
        this._overlays.delete(window);
        this._pictures.delete(window);
        this._dropMirror(window);
        this._dropSticker(window);
        this._corrections?.delete(window);
    }

    _readIndex(window) {
        const sticker = STICKER_PATTERN.exec(window.get_title() ?? '');
        if (sticker) {
            this._overlays.delete(window);
            this._stickers.set(window, {id: sticker[1], dx: Number(sticker[2]), dy: Number(sticker[3]), clone: null});
            this._applyType(window);
            this._attachSticker(window);
            return;
        }
        const picture = PICTURE_PATTERN.exec(window.get_title() ?? '');
        if (picture) {
            this._overlays.delete(window);
            this._pictures.set(window, Number(picture[1]));
            this._applyType(window);
            this._position(window);
            try {
                window.lower();
            } catch {}
            this._mirrorPicture(window);
            return;
        }
        const match = TITLE_PATTERN.exec(window.get_title() ?? '');
        if (!match)
            return;
        this._overlays.set(window, Number(match[1]));
        this._position(window);
        log(this.describeOverlays());
    }

    _applyType(window) {
        const behind = this._behindWindows || this._pictures.has(window) || this._stickers.has(window);
        const type = behind ? Meta.WindowType.DESKTOP : Meta.WindowType.DOCK;
        try {
            if (window.set_type) {
                window.set_type(type);
                window.hide_from_window_list?.();
            } else if (this._client) {
                if (behind)
                    this._client.make_desktop?.(window);
                else
                    this._client.make_dock?.(window);
                this._client.hide_from_window_list?.(window);
            } else if (!behind) {
                window.make_above();
            }
        } catch (error) {
            log(`nie można ustawić typu okna nakładki: ${error.message}`);
        }
    }

    _mirrorPicture(window) {
        const group = Main.layoutManager._backgroundGroup;
        if (!group || this._mirrors.has(window) || !this._pictures.has(window))
            return;
        const actor = window.get_compositor_private();
        if (!actor) {
            GLib.idle_add(GLib.PRIORITY_HIGH, () => {
                this._mirrorPicture(window);
                return GLib.SOURCE_REMOVE;
            });
            return;
        }
        actor.opacity = 0;
        const clone = new Clutter.Clone({source: actor, reactive: false});
        clone.add_constraint(new Clutter.BindConstraint({source: actor, coordinate: Clutter.BindCoordinate.POSITION}));
        group.add_child(clone);
        this._mirrors.set(window, clone);
        group.connectObject('child-added', (_group, child) => {
            if (![...this._mirrors.values()].includes(child))
                this._raiseMirrors();
        }, this);
    }

    _raiseMirrors() {
        const group = Main.layoutManager._backgroundGroup;
        for (const clone of this._mirrors.values())
            group?.set_child_above_sibling(clone, null);
    }

    _dropMirror(window) {
        const clone = this._mirrors.get(window);
        if (!clone)
            return;
        this._mirrors.delete(window);
        try {
            clone.destroy();
        } catch {}
        const actor = window.get_compositor_private?.();
        if (actor)
            actor.opacity = 255;
    }

    _dropMirrors() {
        for (const window of [...this._mirrors.keys()])
            this._dropMirror(window);
        Main.layoutManager._backgroundGroup?.disconnectObject(this);
    }

    _attachSticker(window) {
        const sticker = this._stickers.get(window);
        const actor = window.get_compositor_private();
        if (!sticker || sticker.clone || !actor) {
            if (sticker && !actor)
                GLib.idle_add(GLib.PRIORITY_HIGH, () => {
                    this._attachSticker(window);
                    return GLib.SOURCE_REMOVE;
                });
            return;
        }
        actor.opacity = 0;
        const target = global.display.list_all_windows().find(other => String(other.get_id()) === sticker.id);
        const targetActor = target?.get_compositor_private();
        if (!targetActor)
            return;
        const frame = target.get_frame_rect();
        const buffer = target.get_buffer_rect();
        sticker.clone = new Clutter.Clone({
            source: actor,
            x: frame.x - buffer.x + sticker.dx,
            y: frame.y - buffer.y + sticker.dy,
            reactive: false,
        });
        targetActor.add_child(sticker.clone);
        this.send(`sticker ${sticker.id}`);
    }

    _dropSticker(window) {
        const sticker = this._stickers.get(window);
        if (!sticker)
            return;
        this._stickers.delete(window);
        try {
            sticker.clone?.destroy();
        } catch {}
    }

    _dropStickers() {
        for (const window of [...this._stickers.keys()])
            this._dropSticker(window);
    }

    describeOverlays() {
        const parts = [];
        for (const [window, index] of this._overlays) {
            const r = window.get_frame_rect();
            parts.push(`nakładka ${index}: typ ${window.get_window_type()} warstwa ${window.get_layer?.() ?? '?'} ` +
                `${r.x},${r.y} ${r.width}×${r.height}`);
        }
        for (const [window, index] of this._pictures) {
            const r = window.get_frame_rect();
            parts.push(`tapeta ${index}: ${r.x},${r.y} ${r.width}×${r.height}`);
        }
        return parts.join('; ') || 'brak nakładek';
    }

    _position(window) {
        const picture = this._pictures.get(window);
        const index = picture ?? this._overlays.get(window);
        if (index === undefined || index < 0 || index >= Main.layoutManager.monitors.length)
            return false;
        const area = picture === undefined ? groundArea(index) : Main.layoutManager.monitors[index];
        const frame = window.get_frame_rect();
        if (frame.x === area.x && frame.y === area.y && frame.width === area.width && frame.height === area.height)
            return false;
        window.move_resize_frame(false, area.x, area.y, area.width, area.height);
        return true;
    }

    _correct(window) {
        const now = GLib.get_monotonic_time();
        const corrections = this._corrections ??= new Map();
        let tries = corrections.get(window);
        if (!tries || now - tries.since >= CORRECTION_WINDOW_US)
            tries = {since: now, count: 0};
        if (tries.count >= MAX_CORRECTIONS)
            return;
        if (this._position(window)) {
            tries.count++;
            corrections.set(window, tries);
        }
    }

    _positionAll() {
        for (const window of [...this._overlays.keys(), ...this._pictures.keys()])
            this._position(window);
    }
}
