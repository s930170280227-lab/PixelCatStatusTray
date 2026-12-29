"""Data-only skins. Files may override a built-in palette, never execute code."""

import json
import re
from pathlib import Path

GLASS = dict(
    name='玻璃',
    ornament='none',
    base='glass',
    background='#101322',
    panel='#1b2035',
    border='#38425d',
    text='#f2f5ff',
    muted='#adb9d7',
    accent='#78eddb',
    secondary='#c2b5ff',
    ink='#102336',
    button='#272e49',
    button_end='#1d233b',
    gradient_start='#81eed6',
    gradient_end='#91b9ff',
    selected='#235057',
    selected_end='#303962',
    radius=13,
    opacity=0.985,
)
CLASSIC = dict(
    GLASS,
    name='經典',
    base='classic',
    background='#10151f',
    panel='#151c28',
    border='#3a4b60',
    text='#e5edf6',
    muted='#a3b1c2',
    accent='#a3ef9a',
    secondary='#c0ffb8',
    ink='#142a20',
    button='#202c3b',
    button_end='#202c3b',
    selected='#a3ef9a',
    selected_end='#a3ef9a',
    radius=0,
    opacity=1,
)
BUILTINS = {'glass': GLASS, 'classic': CLASSIC}


def parse(raw):
    if not isinstance(raw, dict) or set(raw) - set(GLASS):
        raise ValueError('未知欄位')
    base = raw.get('base', 'glass')
    if base not in BUILTINS:
        raise ValueError('base')
    name = raw.get('name')
    if not isinstance(name, str) or not name.strip() or len(name) > 24 or not name.isprintable():
        raise ValueError('name')
    theme = {**BUILTINS[base], **raw, 'name': name.strip()}
    for key, val in theme.items():
        if key == 'ornament':
            if val not in (
                'none',
                'wilds',
                'circuit',
                'slash',
                'orbit',
                'oneui',
                'oneui_dark',
                'rog',
                'frosted',
                'soft',
                'lofi',
                'island',
                'blocks',
            ):
                raise ValueError(key)
            continue
        if key in ('base', 'name'):
            continue
        if key == 'radius':
            if type(val) != int or not 0 <= val <= 18:
                raise ValueError(key)
        elif key == 'opacity':
            if type(val) not in (int, float) or not 0.8 <= val <= 1:
                raise ValueError(key)
        elif not isinstance(val, str) or not re.fullmatch('#[0-9a-fA-F]{6}', val):
            raise ValueError(key)
    if base == 'classic':
        theme['selected'] = raw.get('selected', theme['accent'])
    elif 'accent' in raw:
        theme['gradient_start'] = raw.get('gradient_start', theme['accent'])
    return theme


def load(folder: Path):
    # Keep glass as a legacy JSON base, never as a selectable built-in.
    skins = {'classic': CLASSIC}
    errors = []
    try:
        files = sorted(folder.glob('*.json'))
    except OSError:
        return skins, ['themes']
    seen = set()
    for file in files:
        try:
            key = file.stem.casefold()
            if key == 'glass':
                continue
            if key in seen or file.stat().st_size > 32768:
                raise ValueError('filename')
            skin = parse(json.loads(file.read_text(encoding='utf-8-sig')))
            if any(k != key and v['name'] == skin['name'] for k, v in skins.items()):
                raise ValueError('name')
            skins[key] = skin
            seen.add(key)
        except (ValueError, TypeError, OSError, RecursionError):
            errors.append(file.name)
    return skins, errors
