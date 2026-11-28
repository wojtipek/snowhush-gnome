import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const PLACEMENT = {
    wallpaper: 'tile',
    centered: 'center',
    scaled: 'fit',
    stretched: 'stretch',
    zoom: 'fill',
    spanned: 'fill',
};

const KEYS = ['picture-uri', 'picture-uri-dark', 'picture-options', 'primary-color'];

function schemaHas(settings, key) {
    try {
        return settings.settings_schema.has_key(key);
    } catch {
        return false;
    }
}

export function parseColor(text) {
    const match = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(text ?? '');
    if (!match)
        return [0, 0, 0];
    return match.slice(1, 4).map(hex => Math.round(parseInt(hex, 16) / 255 * 1000) / 1000);
}

export function slideshowPicture(contents) {
    const file = /<file>\s*([^<\s][^<]*?)\s*<\/file>/.exec(contents);
    if (file)
        return file[1];
    const size = /<size[^>]*>\s*([^<\s][^<]*?)\s*<\/size>/.exec(contents);
    return size ? size[1] : null;
}

export class Backdrop {
    constructor(onChange) {
        this._onChange = onChange;
        this._background = new Gio.Settings({schema_id: 'org.gnome.desktop.background'});
        this._interface = new Gio.Settings({schema_id: 'org.gnome.desktop.interface'});
        for (const key of KEYS) {
            if (schemaHas(this._background, key))
                this._background.connectObject(`changed::${key}`, () => this._changed(), this);
        }
        if (schemaHas(this._interface, 'color-scheme'))
            this._interface.connectObject('changed::color-scheme', () => this._changed(), this);
    }

    _changed() {
        this._onChange(this.command());
    }

    path() {
        const background = this._background;
        if (background.get_string('picture-options') === 'none')
            return null;
        const dark = schemaHas(this._interface, 'color-scheme') && this._interface.get_string('color-scheme') === 'prefer-dark';
        let uri = background.get_string('picture-uri');
        if (dark && schemaHas(background, 'picture-uri-dark') && background.get_string('picture-uri-dark'))
            uri = background.get_string('picture-uri-dark');
        if (!uri)
            return null;
        let path = uri.startsWith('/') ? uri : Gio.File.new_for_uri(uri).get_path();
        if (path?.endsWith('.xml')) {
            try {
                const [, bytes] = GLib.file_get_contents(path);
                path = slideshowPicture(new TextDecoder().decode(bytes));
            } catch {
                path = null;
            }
        }
        return path || null;
    }

    command() {
        const path = this.path();
        if (!path)
            return 'wallpaper none';
        const placement = PLACEMENT[this._background.get_string('picture-options')] ?? 'fill';
        const fill = parseColor(this._background.get_string('primary-color')).join(',');
        return `wallpaper ${placement} ${fill} ${path}`;
    }

    destroy() {
        this._background.disconnectObject(this);
        this._interface.disconnectObject(this);
    }
}
