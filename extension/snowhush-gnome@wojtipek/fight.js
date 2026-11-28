import {_} from './i18n.js';

export const NOTICES = {
    'fight.copied': 'Link skopiowany',
    'fight.nolink': 'W schowku nie ma linku z zaproszeniem',
};

const STATES = {
    opening: 'Otwieram pokój…',
    joining: 'Dołączam…',
    waiting: 'Link skopiowany – czekam na znajomych',
    youwon: 'Wygrywasz!',
};

const FAILURES = {
    unavailable: 'Gra przez internet jest teraz niedostępna',
    full: 'Pokój jest pełny',
    closed: 'Pokój został zamknięty',
    failed: 'Nie udało się połączyć',
};

export function fightText(status) {
    const [kind, ...rest] = status;
    if (!kind || kind === '-')
        return null;
    if (STATES[kind])
        return _(STATES[kind]);
    if (kind === 'won')
        return _('%s wygrywa!').replace('%s', rest[0] ?? '');
    if (kind === 'failed')
        return _(FAILURES[rest[0]] ?? FAILURES.failed);
    if (kind === 'players') {
        const parts = [];
        for (let i = 0; i + 1 < rest.length; i += 2)
            parts.push(`${rest[i] || _('Ty')} ♥${rest[i + 1]}`);
        return parts.join(' · ');
    }
    return null;
}
