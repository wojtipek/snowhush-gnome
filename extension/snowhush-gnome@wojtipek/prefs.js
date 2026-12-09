import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';

import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

import {_, LANGUAGES, setLanguage} from './i18n.js';

const HOLIDAYS = [
    ['halloween-days', 'Halloween', [
        ['season', 'Od 30 października do 1 listopada'],
        ['always', 'Zawsze'],
        ['off', 'Wyłączone'],
    ]],
    ['new-year-days', 'Nowy Rok', [
        ['season', 'Od 1 grudnia do 8 stycznia'],
        ['always', 'Zawsze'],
        ['off', 'Wyłączone'],
    ]],
];

const STRENGTHS = [0, 25, 50, 75, 100];
const ARROWS = ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'];

const SWITCHES = [
    ['melt', 'Topnienie'],
    ['over-windows', 'Płatki nad oknami'],
    ['behind-windows', 'Za oknami'],
    ['sharp', 'Ostrzejszy obraz'],
    ['idle-slowdown', 'Wolniej po 5 min bezczynności'],
    ['rest-when-hidden', 'Pauza, gdy okno zasłania śnieg'],
    ['battery-slowdown', 'Wolniej na baterii'],
    ['depth', 'Głębia tapety'],
];

export default class SnowhushPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        window._settings = settings;
        window.set_default_size(480, 640);
        setLanguage(settings.get_string('language'));

        const labels = [];
        const page = new Adw.PreferencesPage({icon_name: 'weather-snow-symbolic'});
        window.add(page);

        const snowGroup = new Adw.PreferencesGroup();
        page.add(snowGroup);
        labels.push([snowGroup, 'Śnieg']);
        const rows = new Map();
        for (const [key, text] of SWITCHES) {
            const row = new Adw.SwitchRow();
            settings.bind(key, row, 'active', 0);
            snowGroup.add(row);
            rows.set(key, row);
            labels.push([row, text]);
        }

        const opacityRow = new Adw.ActionRow();
        const opacity = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 10, 100, 5);
        opacity.set_size_request(200, -1);
        opacity.valign = Gtk.Align.CENTER;
        opacity.draw_value = true;
        opacity.value_pos = Gtk.PositionType.LEFT;
        opacity.set_format_value_func((_scale, value) => `${Math.round(value)}%`);
        opacity.set_value(settings.get_int('opacity'));
        opacity.connect('value-changed', () => {
            const value = Math.round(opacity.get_value());
            if (value !== settings.get_int('opacity'))
                settings.set_int('opacity', value);
        });
        settings.connect('changed::opacity', () => {
            if (Math.round(opacity.get_value()) !== settings.get_int('opacity'))
                opacity.set_value(settings.get_int('opacity'));
        });
        opacityRow.add_suffix(opacity);
        snowGroup.add(opacityRow);
        labels.push([opacityRow, 'Widoczność opadów']);

        const holidays = HOLIDAYS.map(([key, title, choices]) => {
            const names = Gtk.StringList.new(choices.map(([, text]) => text));
            const row = new Adw.ComboRow({model: names});
            snowGroup.add(row);
            labels.push([row, title]);
            return {key, choices, names, row};
        });

        const windGroup = new Adw.PreferencesGroup();
        page.add(windGroup);
        labels.push([windGroup, 'Wiatr']);
        const strengths = Gtk.StringList.new(STRENGTHS.map(value => value ? `${value}%` : ''));
        const strengthRow = new Adw.ComboRow({model: strengths});
        windGroup.add(strengthRow);
        labels.push([strengthRow, 'Siła']);
        const directionRow = new Adw.ComboRow({model: Gtk.StringList.new(ARROWS)});
        windGroup.add(directionRow);
        labels.push([directionRow, 'Kierunek']);
        const randomRow = new Adw.SwitchRow();
        settings.bind('wind-random', randomRow, 'active', 0);
        windGroup.add(randomRow);
        labels.push([randomRow, 'Losowy']);
        const resetRow = new Adw.ActionRow({activatable: true});
        windGroup.add(resetRow);
        labels.push([resetRow, 'Przywróć']);

        const languageGroup = new Adw.PreferencesGroup();
        page.add(languageGroup);
        const sorted = [...LANGUAGES].sort(([, a], [, b]) => a.localeCompare(b));
        const codes = ['', ...sorted.map(([code]) => code)];
        const names = Gtk.StringList.new(['', ...sorted.map(([, name]) => name)]);
        const languageRow = new Adw.ComboRow({model: names});
        languageGroup.add(languageRow);
        labels.push([languageRow, 'Język']);

        let updating = false;
        const relabel = () => {
            updating = true;
            setLanguage(settings.get_string('language'));
            window.title = _('Snowhush dla GNOME');
            page.title = _('Opcje');
            for (const [widget, text] of labels)
                widget.title = _(text);
            names.splice(0, 1, [_('Automatycznie')]);
            strengths.splice(0, 1, [_('Bezwietrznie')]);
            syncWind();
            for (const holiday of holidays) {
                holiday.names.splice(0, holiday.choices.length, holiday.choices.map(([, text]) => _(text)));
                syncHoliday(holiday);
            }
            updating = false;
        };
        const syncLanguage = () => {
            const index = Math.max(0, codes.indexOf(settings.get_string('language')));
            if (languageRow.selected !== index) {
                updating = true;
                languageRow.selected = index;
                updating = false;
            }
        };
        const syncHoliday = ({key, choices, row}) => {
            const index = Math.max(0, choices.findIndex(([value]) => value === settings.get_string(key)));
            if (row.selected !== index) {
                const was = updating;
                updating = true;
                row.selected = index;
                updating = was;
            }
        };
        const syncWind = () => {
            const was = updating;
            updating = true;
            const strength = settings.get_int('wind');
            const near = STRENGTHS.reduce((best, value) => Math.abs(value - strength) < Math.abs(best - strength) ? value : best);
            strengthRow.selected = STRENGTHS.indexOf(near);
            directionRow.selected = Math.round(settings.get_int('wind-direction') / 45) % ARROWS.length;
            updating = was;
            const random = settings.get_boolean('wind-random');
            strengthRow.sensitive = !random;
            directionRow.sensitive = !random && strength > 0;
            resetRow.sensitive = random || strength > 0 || settings.get_int('wind-direction') !== 90;
        };
        const syncSensitive = () => {
            const behind = settings.get_boolean('behind-windows');
            rows.get('over-windows').sensitive = !behind;
            rows.get('rest-when-hidden').sensitive = behind || !settings.get_boolean('over-windows');
        };

        relabel();
        syncLanguage();
        syncSensitive();
        for (const holiday of holidays) {
            holiday.row.connect('notify::selected', () => {
                if (updating)
                    return;
                const value = holiday.choices[holiday.row.selected]?.[0] ?? 'season';
                if (settings.get_string(holiday.key) !== value)
                    settings.set_string(holiday.key, value);
            });
            settings.connect(`changed::${holiday.key}`, () => syncHoliday(holiday));
        }
        strengthRow.connect('notify::selected', () => {
            if (!updating)
                settings.set_int('wind', STRENGTHS[strengthRow.selected] ?? 0);
        });
        directionRow.connect('notify::selected', () => {
            if (!updating)
                settings.set_int('wind-direction', directionRow.selected * 45);
        });
        resetRow.connect('activated', () => {
            settings.set_boolean('wind-random', false);
            settings.set_int('wind', 0);
            settings.set_int('wind-direction', 90);
        });
        for (const key of ['wind', 'wind-direction', 'wind-random'])
            settings.connect(`changed::${key}`, syncWind);
        languageRow.connect('notify::selected', () => {
            if (updating)
                return;
            const code = codes[languageRow.selected] ?? '';
            if (settings.get_string('language') !== code)
                settings.set_string('language', code);
        });
        settings.connect('changed::language', () => {
            relabel();
            syncLanguage();
        });
        settings.connect('changed::behind-windows', syncSensitive);
        settings.connect('changed::over-windows', syncSensitive);
    }
}
