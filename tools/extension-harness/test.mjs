import assert from 'node:assert/strict';
import {Emitter} from './mocks/common.mjs';
import Meta, {FakeWindow} from './mocks/gi-Meta.mjs';
import * as Main from './mocks/shell-main.mjs';

const EXT = '../../extension/snowhush-gnome@wojtipek';

globalThis.spawned = [];
globalThis.timeouts = [];
const laters = [];
const written = [];
let partialNext = false;
const pendingWrites = [];

globalThis.makeProcess = () => {
    const stdin = {
        closed: false,
        write_bytes_async(bytes, prio, cancellable, cb) {
            const text = new TextDecoder().decode(bytes.data);
            const n = partialNext ? Math.ceil(bytes.data.length / 2) : bytes.data.length;
            partialNext = !partialNext;
            written.push(text.slice(0, new TextDecoder().decode(bytes.data.subarray(0, n)).length));
            pendingWrites.push(() => cb(stdin, n));
        },
        write_bytes_finish(n) { return n; },
        can_poll() { return !!globalThis.pollable; },
        is_writable() { return true; },
        write_nonblocking(data) {
            written.push(new TextDecoder().decode(data));
            return data.length;
        },
        close_async(p, c, cb) { stdin.closed = true; cb(stdin, null); },
        close_finish() {},
    };
    const proc = {
        identifier: '4242',
        get_identifier() { return this.identifier; },
        get_stdin_pipe: () => stdin,
        get_stdout_pipe: () => ({}),
        wait_async(c, cb) { proc._wait = cb; },
        wait_finish() {},
        get_if_exited: () => true,
        get_exit_status: () => 1,
        force_exit() { proc.killed = true; },
        stdin,
    };
    globalThis.lastProcess = proc;
    return proc;
};

const display = Object.assign(new Emitter(), {
    get_monitor_scale: i => (i === 0 ? 1.25 : 1),
    get_n_monitors: () => 2,
    get_monitor_in_fullscreen: i => fullscreen.has(i),
});
const fullscreen = new Set();
const workspaces = [{index: 0}, {index: 1}];
let activeWorkspace = 0;
let actors = [];
const idleMonitor = {
    watches: new Map(), next: 1,
    get_idletime: () => 0,
    add_idle_watch(ms, fn) { const id = this.next++; this.watches.set(id, {kind: 'idle', ms, fn}); return id; },
    add_user_active_watch(fn) { const id = this.next++; this.watches.set(id, {kind: 'active', fn}); return id; },
    remove_watch(id) { this.watches.delete(id); },
    fire(kind) { for (const [id, w] of [...this.watches]) if (w.kind === kind) { if (kind === 'active') this.watches.delete(id); w.fn(); } },
};
let pointer = [100, 200];
function pointerAt(x, y) {
    pointer = [x, y];
    for (const fn of [...(globalThis.sources ?? new Map()).values()])
        fn();
}
const stage = new Emitter();
stage.get_event_actor = event => event.actor;
globalThis.global = {
    stage,
    backend: {get_core_idle_monitor: () => idleMonitor},
    display,
    context: {},
    workspace_manager: Object.assign(new Emitter(), {get_active_workspace: () => workspaces[activeWorkspace], get_active_workspace_index: () => activeWorkspace}),
    compositor: {get_laters: () => ({add(type, fn) { laters.push(fn); return laters.length; }, remove() {}})},
    get_window_actors: () => actors,
    get_pointer: () => pointer,
};

function drainWrites() {
    while (pendingWrites.length)
        pendingWrites.shift()();
}
function runLaters() {
    while (laters.length)
        laters.shift()();
}
function sent() {
    drainWrites();
    const text = written.join('');
    written.length = 0;
    return text.split('\n').filter(Boolean);
}

const {Engine} = await import(`${EXT}/engine.js`);
const {Scout} = await import(`${EXT}/scout.js`);

const back = new FakeWindow({id: 1, rect: {x: 100, y: 200, width: 800, height: 600}});
const front = new FakeWindow({id: 2, rect: {x: 300, y: 100, width: 400, height: 300}, maximized: 0});
const maximized = new FakeWindow({id: 3, rect: {x: 0, y: 32, width: 1920, height: 1048}, maximized: 3});
const otherWs = new FakeWindow({id: 4, ws: 1, rect: {x: 10, y: 10, width: 300, height: 300}});
const minimized = new FakeWindow({id: 5, minimized: true, rect: {x: 10, y: 10, width: 300, height: 300}});
const menu = new FakeWindow({id: 6, type: 10, rect: {x: 50, y: 60, width: 120, height: 200}});
const desktopIcons = new FakeWindow({id: 7, type: 1, rect: {x: 0, y: 0, width: 1920, height: 1080}});
actors = [desktopIcons, maximized, back, otherWs, minimized, front, menu].map(w => ({meta_window: w, visible: true}));

let started = 0;
const engine = new Engine('/ext/bin/snowhush-engine', () => started++);
const scout = new Scout(engine);
engine.start();
assert.deepEqual(globalThis.spawned[0], ['/ext/bin/snowhush-engine'], 'silnik uruchomiony z właściwą ścieżką');
assert.equal(started, 1);
scout.start();
let lines = sent();
assert.ok(lines.includes('monitors 0:0,32,1920,1048,1.250,0,0,1920,1080,0 1:1920,0,2560,1440,1.000,1920,0,2560,1440,0'), `monitory: ${lines}`);
assert.ok(lines.includes('covered 0'), 'nic nie zasłania');
assert.ok(lines.includes('power normal'));
assert.ok(lines.includes('elsewhere 4'), `okno na innym obszarze: ${lines}`);
const windowsLine = lines.find(l => l.startsWith('windows'));
assert.equal(windowsLine, 'windows 0 6:50,60,120,200,4 2:300,100,400,300,8 1:100,200,800,600,8 3:0,32,1920,1048,1',
    'okna od najbliższego, bez zminimalizowanych, pulpitu i okien z innego obszaru');
assert.ok(lines.includes('cursor 100 200'));

display.emit('grab-op-begin', front, Meta.GrabOp.MOVING);
lines = sent();
assert.equal(lines[0], 'drag 2', `przeciągane okno najpierw: ${lines}`);
globalThis.pollable = true;
const pending = pendingWrites.length;
front.rect = {x: 310, y: 105, width: 400, height: 300};
front.emit('position-changed');
runLaters();
assert.equal(pendingWrites.length, pending, 'zapis od razu, bez czekania na pętlę');
const direct = written.join('').split('\n').filter(Boolean);
written.length = 0;
assert.ok(direct[0].startsWith('windows 1 '), `od razu do silnika: ${direct}`);
globalThis.pollable = false;
assert.ok(lines.some(l => l.startsWith('windows 1 ')), 'początek przeciągania');
front.rect = {x: 320, y: 110, width: 400, height: 300};
front.emit('position-changed');
front.rect = {x: 340, y: 120, width: 400, height: 300};
front.emit('position-changed');
assert.equal(laters.length, 1, 'zmiany z jednej klatki łączone');
runLaters();
lines = sent();
assert.equal(lines.filter(l => l.startsWith('windows')).length, 1);
assert.ok(lines[0].includes('2:340,120,400,300,8'));
display.emit('grab-op-end');
lines = sent();
assert.ok(lines.includes('drag 0') && lines.some(l => l.startsWith('windows 0 ')), 'koniec przeciągania');
display.emit('grab-op-begin', front, Meta.GrabOp.RESIZING_SE);
assert.ok(!sent().some(l => l.startsWith('drag 2')), 'zmiana rozmiaru bez naklejki');
display.emit('grab-op-end');
sent();

pointerAt(500.4, 600.6);
assert.deepEqual(sent(), ['cursor 500 601']);
pointerAt(500.2, 600.7);
assert.deepEqual(sent(), []);

for (let i = 0; i < 50; i++)
    pointerAt(i, i);
lines = sent();
assert.ok(lines.length <= 3, `kursor sklejony: ${lines.length} wiadomości`);
assert.equal(lines.at(-1), 'cursor 49 49');

Main.overview.visible = true;
Main.overview.emit('showing');
assert.deepEqual(sent(), ['covered 1']);
Main.overview.visible = false;
Main.overview.emit('hidden');
fullscreen.add(1);
display.emit('in-fullscreen-changed');
assert.equal(sent().at(-1), 'covered 0 1');
fullscreen.clear();
Main.sessionMode.isLocked = true;
Main.sessionMode.emit('updated');
assert.deepEqual(sent(), ['covered 1']);
Main.sessionMode.isLocked = false;
Main.sessionMode.emit('updated');
sent();

assert.ok([...idleMonitor.watches.values()].some(w => w.kind === 'idle' && w.ms === 300000), 'czujka bezczynności 5 min');
idleMonitor.fire('idle');
assert.ok(sent().includes('idle 1'), 'bezczynność zgłoszona');
idleMonitor.fire('active');
assert.ok(sent().includes('idle 0'), 'powrót aktywności zgłoszony');

activeWorkspace = 1;
global.workspace_manager.emit('active-workspace-changed');
lines = sent();
assert.equal(lines[0], 'workspace');
assert.ok(lines.includes('slide -6000'), `wiatr w lewo przy przejściu w prawo: ${lines}`);
assert.ok(lines.some(l => l.startsWith('windows 0 4:')), `okna nowego obszaru: ${lines}`);
assert.ok(lines.includes('elsewhere 2 1 3'), `stare okna „gdzie indziej”: ${lines}`);
activeWorkspace = 0;
global.workspace_manager.emit('active-workspace-changed');
assert.ok(sent().includes('slide 6000'), 'wiatr w prawo przy powrocie');

scout.setSwitching(true);
lines = sent();
assert.ok(lines.includes('elsewhere 2 4 1 3'), `wszystkie okna „gdzie indziej”: ${lines}`);
assert.ok(lines.includes('windows 0'), `żadnych okien: ${lines}`);
scout.setSwitching(false);
lines = sent();
assert.ok(lines.includes('elsewhere 4'), `po animacji: ${lines}`);
assert.ok(lines.some(l => l.startsWith('windows 0 6:') && l.includes('2:')), `okna wracają: ${lines}`);

const overlay = new FakeWindow({id: 99, title: null, rect: {x: 0, y: 0, width: 1, height: 1}});
overlay._owner = globalThis.lastProcess;
actors.push({meta_window: overlay, visible: true});
display.emit('window-created', overlay);
assert.equal(overlay.setType, 2, 'typ DOCK');
assert.ok(overlay.hidden && overlay.sticky);
assert.equal(overlay.moves.length, 0, 'bez tytułu nie wiadomo, który monitor');
overlay.title = 'snowhush-overlay-1';
overlay.emit('notify::title');
assert.deepEqual(overlay.moves.at(-1), [1920, 0, 2560, 1440], 'ustawiona na monitorze 1');
runLaters();
scout._sendWindows(true);
assert.ok(!sent().join(' ').includes('99:'), 'nakładka nie jest traktowana jak okno');
engine.setBehindWindows(true);
assert.equal(overlay.setType, 1, 'typ DESKTOP za oknami');
engine.setBehindWindows(false);

const wallpaperWindow = new FakeWindow({id: 98, title: 'snowhush-wallpaper-0', rect: {x: 0, y: 0, width: 1, height: 1}});
wallpaperWindow._owner = globalThis.lastProcess;
wallpaperWindow.lower = function () { this.lowered = (this.lowered ?? 0) + 1; };
wallpaperWindow.actor = {opacity: 255};
actors.push({meta_window: wallpaperWindow, visible: true});
display.emit('window-created', wallpaperWindow);
assert.equal(wallpaperWindow.setType, 1, 'tapeta zawsze jako DESKTOP');
assert.deepEqual(wallpaperWindow.moves.at(-1), [0, 0, 1920, 1080], 'tapeta na cały monitor, także pod paskiem');
assert.ok(wallpaperWindow.lowered >= 1, 'tapeta pod nakładką');
assert.ok(engine.isPicture(wallpaperWindow) && !engine.isPicture(overlay));
const backgrounds = Main.layoutManager._backgroundGroup;
const mirror = backgrounds.children.at(-1);
assert.ok(mirror?.source === wallpaperWindow.actor && wallpaperWindow.actor.opacity === 0, 'śnieg tapety rysowany pod wszystkimi oknami, także pod ikonami');
assert.equal(mirror.constraints[0].source, wallpaperWindow.actor, 'kopia trzyma pozycję okna tapety');
backgrounds.add_child({name: 'nowa tapeta'});
assert.equal(backgrounds.children.at(-1), mirror, 'nowa tapeta GNOME nie przykrywa śniegu');
scout._sendWindows(true);
assert.ok(!sent().join(' ').includes('98:'), 'tapeta nie jest traktowana jak okno');
engine.setBehindWindows(true);
assert.equal(wallpaperWindow.setType, 1);
assert.ok(wallpaperWindow.lowered >= 2, 'po przejściu za okna tapeta znów na spód');
engine.setBehindWindows(false);

const target = new FakeWindow({id: 2, rect: {x: 300, y: 100, width: 400, height: 300}, buffer: {x: 280, y: 80, width: 440, height: 340}});
target.actor = {children: [], add_child(child) { this.children.push(child); }};
display.list_all_windows = () => [front, target];
const stickerWindow = new FakeWindow({id: 97, title: 'snowhush-drift-2:-40,-240', rect: {x: 0, y: 0, width: 480, height: 264}});
stickerWindow._owner = globalThis.lastProcess;
stickerWindow.actor = {opacity: 255};
display.list_all_windows = () => [target, stickerWindow];
display.emit('window-created', stickerWindow);
assert.equal(stickerWindow.setType, 1, 'naklejka jako DESKTOP');
assert.equal(stickerWindow.actor.opacity, 0, 'sama naklejka niewidoczna');
const clone = target.actor.children[0];
assert.ok(clone && clone.source === stickerWindow.actor, 'kopia naklejki przyklejona do okna');
assert.deepEqual([clone.x, clone.y], [20 - 40, 20 - 240], 'położenie względem ramki okna');
assert.ok(sent().includes('sticker 2'), 'silnik wie, że naklejka siedzi');
scout._sendWindows(true);
assert.ok(!sent().join(' ').includes('97:'), 'naklejka nie jest traktowana jak okno');
stickerWindow.emit('unmanaged');
assert.ok(clone.destroyed, 'kopia znika z naklejką');

Main.layoutManager.getWorkAreaForMonitor = i => ({x: 1920, y: 40, width: 2500, height: 1400});
display.emit('workareas-changed');
assert.deepEqual(overlay.moves.at(-1), [1920, 40, 2500, 1400], 'obszar sięga dołu monitora');
const {groundArea} = await import(`${EXT}/engine.js`);
assert.deepEqual(groundArea(1), {x: 1920, y: 40, width: 2500, height: 1400, shelf: 0});
const realWorkArea = Main.layoutManager.getWorkAreaForMonitor;
Main.layoutManager.getWorkAreaForMonitor = i => ({x: 0, y: 32, width: 1920, height: 984});
assert.deepEqual(groundArea(0), {x: 0, y: 32, width: 1920, height: 1048, shelf: 64}, 'pas stałego doku u dołu');
Main.layoutManager.getWorkAreaForMonitor = realWorkArea;

overlay.rect = {x: 1920, y: 0, width: 2500, height: 1400};
const movesBefore = overlay.moves.length;
overlay.emit('size-changed');
assert.deepEqual(overlay.moves.at(-1), [1920, 40, 2500, 1400], 'nakładka poprawiona po niedokończonym przesunięciu');
overlay.emit('position-changed');
assert.equal(overlay.moves.length, movesBefore + 1, 'na miejscu: bez kolejnych przesunięć');
overlay.move_resize_frame = function (u, x, y, w, h) { this.moves.push([x, y, w, h]); };
for (let k = 0; k < 20; k++)
    overlay.emit('position-changed');
assert.ok(overlay.moves.length <= movesBefore + 1 + 5, `ogranicznik prób: ${overlay.moves.length - movesBefore}`);
delete overlay.move_resize_frame;

const first = globalThis.lastProcess;
first._wait(first, null);
assert.equal(globalThis.timeouts.length, 1, 'zaplanowany restart');
globalThis.timeouts.shift()();
assert.equal(globalThis.spawned.length, 2, 'drugi start');
assert.equal(started, 2);

scout.stop();
engine.destroy();
assert.ok(globalThis.lastProcess.stdin.closed, 'wejście zamknięte');
globalThis.timeouts.forEach(fn => fn());
assert.ok(globalThis.lastProcess.killed, 'silnik zabity po czasie');
assert.equal(display.count('window-created'), 0, 'sygnały odłączone');
assert.equal(front.count('position-changed'), 0, 'sygnały okien odłączone');
assert.equal(globalThis.sources?.size ?? 0, 0, 'kursor nieobserwowany');
const i18n = await import(`${EXT}/i18n.js`);
const pick = i18n.pickLanguage;
assert.equal(pick(['pl_PL.UTF-8', 'pl', 'C']), null, 'polski = podstawa');
assert.equal(pick(['en_US.UTF-8', 'en_US', 'en', 'C']), 'en', 'amerykański → brytyjski');
assert.equal(pick(['es_ES.UTF-8', 'es', 'C']), 'es', 'Hiszpania → meksykański');
assert.equal(pick(['pt_PT.UTF-8', 'pt', 'C']), 'pt', 'Portugalia → brazylijski');
assert.equal(pick(['it_IT.UTF-8', 'it', 'C']), 'la', 'włoski jest spoza listy → łacina');
assert.equal(pick(['fr_FR.UTF-8', 'fr', 'C']), 'la', 'spoza listy → łacina');
assert.equal(pick(['fr_FR.UTF-8', 'fr', 'de_DE', 'de', 'C']), 'de', 'kolejny język z preferencji');
assert.equal(pick(['C']), 'la', 'brak języka → łacina');
assert.equal(pick(['sr_RS@latin', 'C']), 'la');
assert.equal(i18n._('Śnieg'), 'Śnieg', 'w atrapie system jest po polsku');
for (const [code, list] of Object.entries(i18n.TRANSLATIONS)) {
    assert.equal(list.length, i18n.POLISH.length, `komplet napisów: ${code}`);
    assert.ok(list.every(text => typeof text === 'string' && text.trim()), `puste napisy: ${code}`);
}
assert.deepEqual(Object.keys(i18n.TRANSLATIONS).sort(),
    ['ca', 'cs', 'de', 'en', 'eo', 'es', 'hr', 'hu', 'la', 'lt', 'pt', 'ru', 'sk', 'uk']);
const fs = await import('node:fs');
const used = ['indicator.js', 'prefs.js'].flatMap(file => fs.readFileSync(new URL(`${EXT}/${file}`, import.meta.url), 'utf8')
    .match(/'([A-ZĆŁŚŻŹ][^']*)'/g).map(m => m.slice(1, -1)));
for (const text of used)
    assert.ok(i18n.POLISH.includes(text), `napis bez tłumaczenia: ${text}`);

class FakeSettings extends Emitter {
    constructor(values) { super(); this.values = values; }
    get_string(k) { return this.values[k]; }
    get_boolean(k) { return this.values[k]; }
    get_int(k) { return this.values[k]; }
    set_string(k, v) { this.values[k] = v; this._changed(k); }
    set_boolean(k, v) { this.values[k] = v; this._changed(k); }
    set_int(k, v) { this.values[k] = v; this._changed(k); }
    get_strv(k) { return [...this.values[k]]; }
    set_strv(k, v) { this.values[k] = [...v]; this._changed(k); }
    get_user_value(k) { return k in (this.user ?? {}) ? {unpack: () => this.user[k]} : null; }
    reset(k) { delete this.user[k]; }
    _changed(k) {
        for (const h of [...this._handlers])
            if (h.name === 'changed' || h.name === `changed::${k}`)
                h.fn(this, k);
    }
    bind(key, obj, prop) {
        obj[prop] = this.values[key];
        this.connect(`changed::${key}`, () => { obj[prop] = this.values[key]; });
    }
}
const menuSettings = new FakeSettings({enabled: true, ground: true, intensity: 75, opacity: 100, mixed: false, mix: ['autumn', 'snow'], language: '', accumulate: true, melt: true,
    'snow-on-windows': true, 'over-windows': true, 'behind-windows': false, sharp: false, 'halloween-days': 'season',
    'idle-slowdown': false, 'rest-when-hidden': false, 'battery-slowdown': false, mode: 'snow', wallpaper: true, depth: true,
    'new-year-days': 'season', 'picture-level': 0, 'fight-throws': 0, wind: 0, 'wind-direction': 90, 'wind-random': false});
let cleared = 0, opened = 0, invited = 0, joined = 0, left = 0;
const {SnowIndicator} = await import(`${EXT}/indicator.js`);
const indicator = new SnowIndicator(menuSettings, () => cleared++, () => opened++, '/ext',
    {invite: () => invited++, join: () => joined++, leave: () => left++});
const toggle = indicator.quickSettingsItems[0];
const menuItems = () => toggle.menu.items.flatMap(i => i.items?.length ? i.items : [i]).filter(i => i.label);
const labels = () => menuItems().map(i => i.label.text);
const item = text => menuItems().find(i => i.label.text === text);
assert.deepEqual(labels(), ['Śnieg', 'Jesienne liście', 'Deszcz', 'Kwiaty wiśni', 'Mieszane', 'Gromadzenie', 'Bitwa na śnieżki', 'Intensywność: 75%', 'Zdmuchnij śnieg', 'Opcje']);
assert.equal(toggle.title, 'Śnieg');
assert.equal(toggle.subtitle, '75%');
assert.equal(toggle.gicon.name, 'weather-snow-symbolic');
assert.deepEqual(toggle.menu.header.slice(1), ['Śnieg', 'Snowhush dla GNOME']);
assert.equal(toggle.menu.header[0].name, 'weather-snow-symbolic');
assert.equal(menuItems()[0].ornament, 2);
assert.equal(menuItems()[1].ornament, 3);
item('Jesienne liście').activate();
assert.equal(menuSettings.values.mode, 'autumn');
assert.equal(toggle.title, 'Liście');
assert.equal(toggle.gicon.file.path, '/ext/icons/leaf-symbolic.svg');
assert.equal(toggle.menu.header[1], 'Liście');
assert.equal(menuItems()[0].ornament, 3);
assert.equal(menuItems()[1].ornament, 2);
assert.ok(labels().includes('Zdmuchnij liście') && !labels().includes('Zdmuchnij śnieg'));
menuSettings.set_string('language', 'de');
assert.equal(toggle.title, 'Laub');
assert.ok(labels().includes('Herbstlaub') && labels().includes('Laub wegpusten'), `${labels()}`);
menuSettings.set_string('language', '');
item('Deszcz').activate();
assert.equal(toggle.title, 'Deszcz');
assert.equal(toggle.gicon.name, 'weather-showers-symbolic');
assert.equal(menuItems()[2].ornament, 2);
assert.equal(toggle._clearItem.visible, false, 'deszcz nic nie zostawia, nie ma czego zdmuchiwać');
item('Kwiaty wiśni').activate();
assert.equal(toggle.title, 'Płatki');
assert.equal(toggle.gicon.file.path, '/ext/icons/blossom-symbolic.svg');
assert.ok(labels().includes('Zdmuchnij płatki'));
item('Śnieg').activate();
assert.equal(menuSettings.values.mode, 'snow');
assert.equal(toggle._clearItem.visible, true);
assert.equal(toggle.title, 'Śnieg');
assert.equal(toggle.gicon.name, 'weather-snow-symbolic');
toggle._intensity.value = 0.254;
assert.equal(menuSettings.values.intensity, 25);
assert.equal(toggle.subtitle, '25%');
assert.ok(labels().includes('Intensywność: 25%'));
menuSettings.set_int('intensity', 60);
assert.equal(toggle._intensity.value, 0.6);

item('Mieszane').toggle();
assert.equal(menuSettings.values.mixed, true);
assert.deepEqual(menuSettings.values.mix, ['autumn', 'snow']);
assert.equal(toggle.title, 'Mieszane');
assert.deepEqual(menuItems().slice(0, 4).map(i => i.ornament), [2, 2, 3, 3]);
assert.ok(labels().includes('Zdmuchnij wszystko'));
item('Deszcz').activate();
assert.deepEqual(menuSettings.values.mix, ['snow', 'rain']);
assert.deepEqual(menuItems().slice(0, 4).map(i => i.ornament), [2, 3, 2, 3]);
assert.ok(labels().includes('Zdmuchnij śnieg'), 'deszcz nie zostawia nic do zdmuchnięcia');
item('Śnieg').activate();
assert.deepEqual(menuSettings.values.mix, ['snow', 'rain'], 'zaznaczona pogoda zostaje');
item('Mieszane').toggle();
assert.equal(menuSettings.values.mixed, false);
assert.equal(toggle.title, 'Deszcz');
item('Śnieg').activate();
assert.equal(toggle.title, 'Śnieg');
const settle = item('Gromadzenie');
const [groundItem, windowsItem, wallpaperItem] = settle.menu.items;
const summary = () => settle.children.find(c => c.children);
const shown = () => summary().children.map(c => c.text ?? c.gicon.file.path);
assert.equal(settle.children.indexOf(summary()), 1, 'podsumowanie przed strzałką');
assert.deepEqual(shown(), ['Wszędzie'], 'wszystkie miejsca włączone: słowo');
assert.equal(wallpaperItem.label.text, 'Na tapecie');
wallpaperItem.toggle();
assert.equal(menuSettings.values.wallpaper, false);
assert.deepEqual(shown(), ['/ext/icons/ground-symbolic.svg', '/ext/icons/window-symbolic.svg'], 'dwa miejsca: ich ikonki');
assert.equal(groundItem.label.text, 'Na dole ekranu');
assert.equal(windowsItem.label.text, 'Na oknach');
groundItem.toggle();
assert.equal(menuSettings.values.ground, false);
assert.deepEqual(shown(), ['/ext/icons/window-symbolic.svg'], 'jedno miejsce: jego ikonka');
windowsItem.toggle();
assert.equal(menuSettings.values['snow-on-windows'], false);
assert.deepEqual(shown(), ['Wyłączone']);
windowsItem.toggle();
groundItem.toggle();
wallpaperItem.toggle();
menuSettings.set_boolean('behind-windows', true);
assert.equal(windowsItem.sensitive, false, 'za oknami śnieg na okna nie spada');
assert.deepEqual(shown(), ['/ext/icons/ground-symbolic.svg', '/ext/icons/wallpaper-symbolic.svg'], 'za oknami nie liczą się okna');
menuSettings.set_boolean('behind-windows', false);
settle.menu.toggle();
assert.equal(summary().visible, false, 'rozwinięte: bez podsumowania');
settle.menu.toggle();
assert.equal(summary().visible, true);
const fightMenu = item('Bitwa na śnieżki');
assert.equal(fightMenu.visible, false, 'bez tapety nie ma bitwy');
indicator.setFight(true, false, false, null);
assert.equal(fightMenu.visible, true);
const [fightStatus, inviteItem, joinItem, leaveItem] = fightMenu.menu.items;
assert.equal(fightStatus.label.text, 'Kliknij bałwana, żeby rzucić w niego śnieżką');
assert.equal(inviteItem.label.text, 'Zaproś znajomych');
assert.equal(leaveItem.visible, false);
inviteItem.activate();
joinItem.activate();
indicator.setFight(true, true, true, 'Ty ♥5 · Ola ♥3');
assert.equal(fightStatus.label.text, 'Ty ♥5 · Ola ♥3');
assert.equal(inviteItem.label.text, 'Skopiuj link z zaproszeniem');
assert.equal(leaveItem.visible, true);
leaveItem.activate();
assert.deepEqual([invited, joined, left], [1, 1, 1]);
menuSettings.set_string('language', 'de');
assert.equal(inviteItem.label.text, 'Einladungslink kopieren');
menuSettings.set_string('language', '');
indicator.setFight(false, false, false, null);
item('Zdmuchnij śnieg').activate();
assert.equal(cleared, 1);
item('Opcje').activate();
assert.equal(opened, 1);

const {default: Prefs} = await import(`${EXT}/prefs.js`);
const window = {add(page) { this.page = page; }, set_default_size() {}, title: ''};
new Prefs(menuSettings).fillPreferencesWindow(window);
const [snowGroup, windGroup, languageGroup] = window.page.children;
assert.equal(window.title, 'Snowhush dla GNOME');
assert.equal(snowGroup.title, 'Śnieg');
assert.deepEqual(snowGroup.children.map(r => r.title),
    ['Topnienie', 'Płatki nad oknami', 'Za oknami', 'Ostrzejszy obraz',
        'Wolniej po 5 min bezczynności', 'Pauza, gdy okno zasłania śnieg', 'Wolniej na baterii', 'Głębia tapety', 'Widoczność opadów', 'Halloween', 'Nowy Rok']);
assert.deepEqual(snowGroup.children.slice(0, 8).map(r => r.active), [true, true, false, false, false, false, false, true]);
const opacityScale = snowGroup.children[8].suffix;
assert.equal(opacityScale.value, 100);
assert.equal(opacityScale.format(null, 40), '40%');
opacityScale.set_value(55);
assert.equal(menuSettings.values.opacity, 55);
menuSettings.set_int('opacity', 30);
assert.equal(opacityScale.value, 30);
const halloweenRow = snowGroup.children[9];
const newYearRow = snowGroup.children[10];
assert.deepEqual(newYearRow.model.items, ['Od 1 grudnia do 8 stycznia', 'Zawsze', 'Wyłączone']);
newYearRow.selected = 2;
assert.equal(menuSettings.values['new-year-days'], 'off');
menuSettings.set_string('new-year-days', 'always');
assert.equal(newYearRow.selected, 1);
menuSettings.set_string('new-year-days', 'season');
assert.deepEqual(halloweenRow.model.items, ['Od 30 października do 1 listopada', 'Zawsze', 'Wyłączone']);
assert.equal(halloweenRow.selected, 0);
halloweenRow.selected = 1;
assert.equal(menuSettings.values['halloween-days'], 'always');
menuSettings.set_string('halloween-days', 'off');
assert.equal(halloweenRow.selected, 2);
menuSettings.set_string('halloween-days', 'season');
assert.equal(snowGroup.children[5].sensitive, false, 'pauza ma sens dopiero, gdy płatki są za oknami');
menuSettings.set_boolean('over-windows', false);
assert.equal(snowGroup.children[5].sensitive, true);
menuSettings.set_boolean('over-windows', true);
const [strengthRow, directionRow, randomRow, resetRow] = windGroup.children;
assert.equal(windGroup.title, 'Wiatr');
assert.deepEqual(windGroup.children.map(r => r.title), ['Siła', 'Kierunek', 'Losowy', 'Przywróć']);
assert.deepEqual(strengthRow.model.items, ['Bezwietrznie', '25%', '50%', '75%', '100%']);
assert.equal(directionRow.model.items.length, 8);
assert.equal(directionRow.sensitive, false, 'bez wiatru nie ma kierunku');
assert.equal(resetRow.sensitive, false);
strengthRow.selected = 2;
assert.equal(menuSettings.values.wind, 50);
assert.equal(directionRow.selected, 2, 'domyślnie w prawo');
assert.equal(directionRow.sensitive, true);
directionRow.selected = 6;
assert.equal(menuSettings.values['wind-direction'], 270);
menuSettings.set_boolean('wind-random', true);
assert.equal(strengthRow.sensitive, false);
resetRow.emit('activated');
assert.deepEqual([menuSettings.values.wind, menuSettings.values['wind-direction'], menuSettings.values['wind-random']], [0, 90, false]);
assert.equal(strengthRow.selected, 0);
assert.equal(resetRow.sensitive, false);
const languageRow = languageGroup.children[0];
assert.equal(languageRow.title, 'Język');
assert.equal(languageRow.model.items.length, 16);
assert.equal(languageRow.model.items[0], 'Automatycznie');
assert.equal(languageRow.selected, 0);
languageRow.selected = languageRow.model.items.indexOf('Latina');
assert.equal(menuSettings.values.language, 'la');
assert.equal(window.title, 'Snowhush ad GNOME');
assert.equal(languageRow.title, 'Lingua');
assert.equal(languageRow.model.items[0], 'Sponte');
assert.equal(windGroup.title, 'Ventus');
assert.equal(strengthRow.model.items[0], 'Tranquillitas');
assert.equal(languageRow.selected, languageRow.model.items.indexOf('Sponte') === 0 ? languageRow.model.items.indexOf('Latina') : -1);
assert.equal(snowGroup.children[0].title, 'Liquefactio');
assert.equal(toggle.title, 'Nix');
assert.ok(labels().includes('Nivem diffla') && labels().includes('Optiones'), `${labels()}`);
menuSettings.set_string('language', 'en');
assert.equal(languageRow.selected, languageRow.model.items.indexOf('English (UK)'));
assert.deepEqual(languageRow.model.items.slice(1, 5), ['Català', 'Čeština', 'Deutsch', 'English (UK)'], 'alfabetycznie');
assert.equal(languageRow.model.items.at(-1), 'Українська');
assert.equal(snowGroup.title, 'Snow');
languageRow.selected = 0;
assert.equal(menuSettings.values.language, '');
assert.equal(toggle.title, 'Śnieg');
assert.equal(languageRow.model.items[0], 'Automatycznie');
menuSettings.set_boolean('behind-windows', true);
assert.equal(snowGroup.children[2].active, true);
assert.equal(snowGroup.children[1].sensitive, false);
assert.equal(snowGroup.children[5].sensitive, true, 'za oknami pauza ma sens');
snowGroup.children[0].active = false;
menuSettings.set_boolean('enabled', false);
assert.equal(toggle.subtitle, null);
assert.equal(item('Zdmuchnij śnieg').sensitive, false);

const {TRANSLATIONS} = await import(`${EXT}/i18n.js`);
for (const [code, list] of Object.entries(TRANSLATIONS))
    assert.equal(list.length, 66, `pełne tłumaczenie: ${code}`);

const background = new FakeSettings({'picture-uri': 'file:///home/u/Obrazy/g%C3%B3ry%201.jpg', 'picture-uri-dark': '', 'picture-options': 'zoom', 'primary-color': '#336699'});
background.settings_schema = {has_key: () => true};
const desktopInterface = new FakeSettings({'color-scheme': 'default'});
desktopInterface.settings_schema = {has_key: () => true};
globalThis.systemSettings = {'org.gnome.desktop.background': background, 'org.gnome.desktop.interface': desktopInterface};
const wallpaperModule = await import(`${EXT}/wallpaper.js`);
assert.equal(wallpaperModule.slideshowPicture('<background><static><duration>1</duration><file>/usr/share/a.jpg</file></static></background>'), '/usr/share/a.jpg');
assert.equal(wallpaperModule.slideshowPicture('<file><size width="1">/x/b.png</size></file>'), '/x/b.png');
assert.deepEqual(wallpaperModule.parseColor('#ff0000'), [1, 0, 0]);
const {clipboard} = await import('./mocks/gi-St.mjs');
const {default: SnowhushExtension} = await import(`${EXT}/extension.js`);
const extSettings = new FakeSettings({...menuSettings.values, 'calm-fps': 20, enabled: false, mode: 'autumn', mixed: false, intensity: 50});
const ext = new SnowhushExtension({path: '/ext'});
extSettings.user = {snowfall: 'heavy', accumulate: false};
ext.getSettings = () => extSettings;
ext.enable();
const extSent = [];
ext._engine = {send: line => extSent.push(line), start() {}, stop() {}, setBehindWindows() {}, destroy() {}};
ext._onEngineStarted();
assert.ok(extSent.includes('set mode autumn'), 'start od razu w liściach, bez podmuchu');
assert.ok(extSent.includes('set intensity 0.75'), 'stary „Gęsty” to 75%');
assert.deepEqual(extSettings.user, {});
assert.ok(extSent.includes('set ground 0') && extSent.includes('set snow-on-windows 0'), 'stare „bez gromadzenia” wyłącza oba miejsca');
assert.ok(extSent.includes('set opacity 0.3'));
assert.ok(extSent.includes('set halloween season'));
assert.ok(extSent.includes('set new-year season'));
assert.ok(extSent.includes('set wallpaper 1') && extSent.includes('set depth 1'));
assert.ok(extSent.includes('wallpaper fill 0.2,0.4,0.6 /home/u/Obrazy/góry 1.jpg'), extSent.join('|'));
assert.ok(extSent.includes('set hint Kliknij bałwana, żeby rzucić w niego śnieżką'));
assert.ok(extSent.includes('set language pl'));
assert.ok(!extSent.some(l => l.startsWith('mode')));
extSent.length = 0;
extSettings.set_string('mode', 'snow');
assert.deepEqual(extSent, ['mode snow 0']);
(await import('./mocks/gi-St.mjs')).default.Settings.get().enable_animations = false;
extSettings.set_string('mode', 'rain');
assert.deepEqual(extSent, ['mode snow 0', 'mode rain 1']);
extSent.length = 0;
const {toggleMixed, pickMode} = await import(`${EXT}/indicator.js`);
toggleMixed(extSettings);
assert.deepEqual(extSent, ['mode snow,rain 1'], 'jedna wiadomość na zmianę');
pickMode(extSettings, 'blossom');
assert.deepEqual(extSent, ['mode snow,rain 1', 'mode rain,blossom 1']);
extSettings.set_int('intensity', 20);
assert.equal(extSent.at(-1), 'set intensity 0.2');
extSettings.set_string('halloween-days', 'always');
assert.equal(extSent.at(-1), 'set halloween always');
extSettings.set_string('new-year-days', 'off');
assert.equal(extSent.at(-1), 'set new-year off');
extSettings.set_int('wind', 75);
assert.equal(extSent.at(-1), 'set wind 75 90 0');
extSettings.set_boolean('wind-random', true);
assert.equal(extSent.at(-1), 'set wind 75 90 1');
background.set_string('picture-options', 'none');
assert.equal(extSent.at(-1), 'wallpaper none');
desktopInterface.set_string('color-scheme', 'prefer-dark');
background.set_string('picture-uri-dark', 'file:///d.png');
background.set_string('picture-options', 'scaled');
assert.equal(extSent.at(-1), 'wallpaper fit 0.2,0.4,0.6 /d.png');

ext._running = true;
ext._syncFight();
const extToggle = ext._indicator.quickSettingsItems[0];
assert.equal(extToggle._fightMenu.visible, true, 'z tapetą i głębią jest bitwa');
ext._engineSaid('fight\t1\t1\tplayers\t\t5\tOla\t3');
assert.equal(extToggle._fightStatus.label.text, 'Ty ♥5 · Ola ♥3');
assert.equal(extToggle._inviteItem.label.text, 'Skopiuj link z zaproszeniem');
ext._engineSaid('fight\t0\t1\twon\tOla');
assert.equal(extToggle._fightStatus.label.text, 'Ola wygrywa!');
ext._engineSaid('fight\t0\t0\tfailed\tfull');
assert.equal(extToggle._fightStatus.label.text, 'Pokój jest pełny');
ext._engineSaid('copy snowhush://join/abc');
assert.equal(clipboard.text, 'snowhush://join/abc');
extSent.length = 0;
ext._joinFight();
assert.deepEqual(extSent, ['fight join snowhush://join/abc']);
ext._engineSaid('picture-level 345');
assert.equal(extSettings.values['picture-level'], 345);
ext._engineSaid('say fight.nolink');
assert.equal(extToggle._fightStatus.label.text, 'W schowku nie ma linku z zaproszeniem');
extSettings.set_boolean('depth', false);
assert.equal(extToggle._fightMenu.visible, false);
ext.disable();

console.log('rozszerzenie: wszystkie testy przeszły');
