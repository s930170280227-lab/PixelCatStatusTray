slint::slint! {
import {ScrollView} from "std-widgets.slint";
export struct Style {
    bg: color, panel: color, edge: color, fg: color, muted: color, accent: color,
    secondary: color, top: color, active: color, rounding: float, kind: int
}
export struct ThemeOption {name:string, surface:color, tint:color, radius:float}
export struct Entry { name:string, pic:image }
export enum LinkState { offline, connecting, online, stopping }

component Glyph inherits Text {
    font-family:"Segoe MDL2 Assets";
    font-size:15px;
    horizontal-alignment:center;
    vertical-alignment:center;
    accessible-role:none;
}

// Keep the bevel layers inside the bounds. The software renderer clips child
// rectangles to a square, even when their parent has a rounded border.
component Relief inherits Rectangle {
    in property <bool> inset;
    in property <length> curve:14px;
    in property <bool> dark;
    in property <color> face:dark ? #242935 : #e6ecf4;
    in property <length> pad:3px;
    in property <color> outline:transparent;
    for i in 4 : Rectangle {
        x:root.pad * i / 4; y:self.x;
        width:root.width - 2*root.pad; height:root.height - 2*root.pad;
        border-radius:root.curve;
        background:root.dark ? (root.inset ? #00000038 : #8398b520) : root.inset ? #657fa622 : #ffffff64;
    }
    for i in 4 : Rectangle {
        x:root.pad * (2 - i / 4); y:self.x;
        width:root.width - 2*root.pad; height:root.height - 2*root.pad;
        border-radius:root.curve;
        background:root.dark ? (root.inset ? #8898b51a : #00000053) : root.inset ? #ffffff70 : #53709c22;
    }
    Rectangle {
        x:root.pad; y:self.x; width:root.width - 2*root.pad; height:root.height - 2*root.pad;
        border-radius:root.curve;
        background:root.face;
        border-width:1px;
        border-color:root.outline;
    }
}

component Field inherits Rectangle {
    in property <Style> s;
    in-out property <string> value <=> input.text;
    in property <string> hint;
    height:30px;
    clip:true;
    background:s.kind == 4 ? #f6f9fe : s.bg;
    border-radius:min(9px,s.rounding * 1px);
    border-color:input.has-focus ? s.accent : s.edge;
    border-width:input.has-focus ? 2px : 1px;
    forward-focus:input;
    if root.value == "" && !input.has-focus : Text {
        x:10px; width:parent.width - 20px; height:parent.height;
        text:root.hint; font-size:13px; color:root.s.muted; vertical-alignment:center;
    }
    input := TextInput {
        x:10px; width:parent.width - 20px; height:parent.height;
        color:root.s.fg; selection-background-color:root.s.accent;
        selection-foreground-color:root.s.bg; single-line:true;
        vertical-alignment:center; font-size:14px;
    }
}

component ActionArea inherits TouchArea {
    mouse-cursor:pointer;
    private property <bool> keys-held;
    out property <bool> down:self.pressed || keys-held;
    out property <bool> show-focus:keys.has-focus && self.enabled;
    callback focused();
    keys := FocusScope {
        width:0px; x:0px; enabled:root.enabled;
        key-pressed(e) => {
            if (e.text == " " || e.text == "\n") {root.keys-held=true; return accept;}
            return reject;
        }
        key-released(e) => {
            if (root.keys-held && (e.text == " " || e.text == "\n")) {
                root.keys-held=false; root.clicked(); return accept;
            }
            return reject;
        }
        changed has-focus => {root.keys-held=false; if (self.has-focus) { root.focused(); }}
    }
}

component Tile inherits Rectangle {
    in property <Style> s;
    in property <string> label;
    in property <string> icon;
    in property <string> hover-label;
    in property <bool> selected;
    in property <bool> primary;
    in property <bool> photos;
    in property <image> pic;
    in property <bool> danger;
    in property <bool> enabled:true;
    in property <bool> choice;
    in property <bool> interactive:true;
    callback tap();
    accessible-role:button;
    accessible-label:label;
    accessible-enabled:enabled && interactive;
    accessible-checkable:choice;
    accessible-checked:selected;
    accessible-action-default => { if(root.enabled && root.interactive){root.tap();} }

    property <bool> pulse:s.kind == 3;
    property <bool> neo:s.kind == 4;
    property <bool> block:s.kind == 1;
    property <bool> wild:s.kind == 2;
    property <bool> lit:selected || primary;
    property <bool> down:area.down;
    property <bool> over:area.has-hover && enabled && interactive;
    callback focused();
    property <color> normal:primary ? s.accent : selected ? s.active : s.top;
    property <color> face:down ? normal.darker(11%) : over ? (neo && !lit ? #f8fbff : normal.brighter(10%)) : normal;
    property <color> ink:danger ? (neo ? #b52c47 : #ffb2ba) :
        primary ? (neo ? #ffffff : #13251f) : selected ? (neo ? s.accent : block || wild ? s.fg : #11281f) : s.fg;
    property <length> dy:down ? (block ? 2px : 1px) : 0px;
    property <length> curve:pulse && !photos ? self.height / 2 : min(self.height / 2, s.rounding * 1px);
    opacity:enabled ? 1 : 0.50;
    animate face { duration:root.block || root.down ? 0ms : 90ms; }

    if root.neo || root.pulse : Relief {
        width:100%; height:100%; dark:root.pulse;
        curve:root.curve - self.pad;
        inset:root.selected || root.down; face:root.face;
        outline:root.neo && root.selected ? #87afed : root.over && !root.lit ? root.s.secondary : root.pulse && !root.lit ? #ffffff10 : transparent;
    }
    if !root.neo && !root.pulse : Rectangle {
        width:100%; height:100%; border-radius:root.curve;
        background:root.face;
        border-width:root.block || (root.selected && root.wild) ? 2px : 1px;
        border-color:root.lit ? root.s.accent : root.over ? root.s.secondary : root.block ? #101611 : root.s.edge;
        if root.block : Rectangle {
            x:2px; y:2px; width:parent.width - 4px; height:parent.height - 4px;
            property <bool> sunk:root.down || root.selected;
            Rectangle { y:0px; height:2px; background:parent.sunk ? #00000050 : #ffffff45; }
            Rectangle { y:parent.height - 3px; height:3px; background:parent.sunk ? #ffffff2d : #00000050; }
            Rectangle { x:0px; y:2px; width:2px; height:parent.height - 5px; background:parent.sunk ? #00000030 : #ffffff28; }
            Rectangle { x:parent.width - 2px; y:2px; width:2px; height:parent.height - 5px; background:parent.sunk ? #ffffff24 : #00000033; }
        }
        if root.wild && (root.lit || root.over) && !root.primary : Rectangle {
            for i in 2 : Rectangle {
                x:i == 0 ? 3px : parent.width - 14px; y:i == 0 ? 3px : parent.height - 14px;
                width:11px; height:11px;
                Rectangle {y:i == 0 ? 0px : 10px; height:1px; background:root.s.secondary;}
                Rectangle {x:i == 0 ? 0px : 10px; width:1px; background:root.s.secondary;}
            }
        }
    }

    if root.photos && root.pic.width > 0 : Image {
        source:root.pic; x:7px; y:7px + root.dy; width:parent.width - 14px;
        height:parent.height - 36px; image-fit:contain;
    }
    if root.photos && root.pic.width == 0 : Glyph {
        text:"\u{e8b9}"; color:root.ink; opacity:0.63; font-size:26px;
        width:parent.width; y:8px; height:parent.height - 36px;
    }

    // Put the check beside the caption, never on top of a photo or a long name.
    property <string> mark:root.choice && root.selected ? "\u{e73e}" : root.icon;
    property <length> indent:mark == "" ? 0px : selected ? 17px : 20px;
    property <length> pad:root.wild || root.block ? 7px : 6px;
    Rectangle {
        x:root.pad; width:parent.width - self.x*2;
        y:(root.photos ? parent.height - 29px : 0px) + root.dy;
        height:root.photos ? 25px : parent.height;
        property <length> group-width:min(self.width, caption.preferred-width + root.indent);
        if root.mark != "" : Glyph {
            x:(parent.width - parent.group-width)/2; width:15px; height:parent.height;
            color:root.selected && (root.wild || root.block) ? root.s.accent : root.ink;
            font-size:14px; text:root.mark;
        }
        caption := Text {
            x:(parent.width - parent.group-width)/2 + root.indent;
            width:parent.group-width - root.indent; height:parent.height;
            color:root.ink;
            text:root.over && root.hover-label != "" ? root.hover-label : root.label;
            font-size:root.choice && !root.photos && self.text.character-count < 6 ? 16px : 14px;
            font-weight:root.lit || root.block ? 700 : 600;
            horizontal-alignment:center; vertical-alignment:center; overflow:elide;
        }
    }
    area := ActionArea { enabled:root.enabled && root.interactive; clicked => {root.tap();} focused => {root.focused();} }
    if area.show-focus : Rectangle {
        x:1px; y:1px; width:parent.width - 2px; height:parent.height - 2px;
        border-width:2px; border-color:root.lit ? root.ink : root.s.accent; border-radius:root.curve;
    }
}


// Pixel logo drawn at integer coordinates so it stays crisp on the dark and light panels.
component CatMark inherits Rectangle {
    in property <color> fill;
    in property <color> ink;
    width:18px; height:14px;
    Rectangle {x:0px; y:4px; width:18px; height:8px; background:root.fill;}
    Rectangle {x:2px; y:12px; width:14px; height:2px; background:root.fill;}
    for i in 2 : Rectangle {
        x:1px + i*12px; y:0px; width:4px; height:4px; background:root.fill;
        Rectangle {x:i == 0 ? 4px : -2px; y:2px; width:2px; height:2px; background:root.fill;}
        Rectangle {x:3px - i*4px; y:6px; width:2px; height:3px; background:root.ink;}
    }
    Rectangle {x:8px; y:9px; width:2px; height:2px; background:root.ink;}
}

component Header inherits Rectangle {
    in property <Style> s;
    in property <string> status;
    in property <string> clock;
    in property <bool> active;
    callback settings();
    private property <bool> pulse:s.kind == 3;
    private property <bool> neo:s.kind == 4;
    private property <bool> wild:s.kind == 2;
    Rectangle {
        x:0px; y:0px; width:root.pulse ? 300px : root.width; height:100%;
        border-radius:root.pulse ? self.height/2 : root.s.rounding * 1px;
        background:root.s.panel;
        border-width:root.wild ? 1px : 0px; border-color:root.s.edge;
        if root.neo : Relief {width:100%; height:100%; curve:14px;}
        if root.wild : Rectangle {
            for i in 2 : Rectangle {
                x:i == 0 ? 4px : parent.width - 18px; y:i == 0 ? 4px : parent.height - 18px;
                width:14px; height:14px;
                Rectangle {y:i == 0 ? 0px : 13px; height:1px; background:root.s.secondary;}
                Rectangle {x:i == 0 ? 0px : 13px; width:1px; background:root.s.secondary;}
            }
        }
        if root.s.kind == 1 : Rectangle {
            y:0px; height:4px; background:#67aa50;
            for i in 23 : Rectangle {x:i*16px; y:0px; width:8px; height:mod(i,3) == 0 ? 7px : 4px; background:#97d75c;}
        }
        if root.pulse : Rectangle {
            x:16px; y:0px; width:36px; height:100%;
            for bar[i] in [10,20,31,16,23,11] : Rectangle {
                x:i * 6px; y:(parent.height - self.height)/2;
                width:4px; height:bar * 1px; border-radius:2px;
                background:i < 2 ? root.s.accent : i == 2 ? #78f0d9 : #78cfff;
            }
        }
        if !root.pulse : CatMark {
            x:15px; y:10px; fill:root.wild ? root.s.secondary : root.s.accent; ink:root.s.panel;
        }
        Text {
            x:root.pulse ? 60px : 40px; y:8px; height:18px; vertical-alignment:center;
            text:"PIXEL CAT"; color:root.wild ? root.s.secondary : root.s.muted;
            font-family:"Segoe UI"; font-size:11px; font-weight:700; letter-spacing:1.7px;
        }
        Text {
            x:root.pulse ? 59px : 14px; y:24px; height:33px; width:root.pulse ? 128px : 153px;
            text:root.status; overflow:elide; vertical-alignment:center; font-weight:700;
            color:root.pulse || root.neo ? root.s.fg : root.s.accent;
            font-size:root.status.character-count > 5 ? (root.pulse ? 18px : 21px) : root.pulse ? 22px : 25px;
        }
        if root.neo : Relief {x:168px; y:11px; width:112px; height:42px; curve:18px; inset:true;}
        if !root.neo && !root.pulse : Rectangle {
            x:169px; y:15px; width:1px; height:34px; background:root.s.edge;
        }
        Text {
            x:root.pulse ? 189px : 168px; y:0px; width:root.pulse ? 99px : 112px; height:parent.height;
            text:root.clock; color:root.neo || root.pulse ? root.s.accent : root.s.fg;
            font-family:"Segoe UI"; font-size:root.neo || root.pulse ? 21px : 23px; font-weight:600;
            horizontal-alignment:center; vertical-alignment:center;
        }
    }
    Tile {
        x:root.pulse ? 307px : 285px; y:(parent.height - self.height)/2;
        width:root.pulse ? 63px : 76px; height:root.pulse ? 62px : 38px;
        s:root.s; label:"設定"; icon:root.pulse ? "" : "\u{e713}"; interactive:!root.active;
        tap=>{root.settings();}
    }
}

// Follow a selection only on entry, move or resize. Manual scrolling stays free.
component StatusScroll inherits ScrollView {
    in property <int> active-row;
    in property <length> pitch;
    in property <length> gap;
    in property <int> rows;
    horizontal-scrollbar-policy:ScrollBarPolicy.always-off;
    vertical-scrollbar-policy:ScrollBarPolicy.always-off;
    viewport-width:self.visible-width;
    viewport-height:max(0px, rows * pitch - gap);
    public function show-row(index:int) {
        if (index >= 0) {
            let top = index * root.pitch;
            let bottom = top + root.pitch - root.gap;
            root.viewport-y = min(0px, max(root.visible-height - root.viewport-height,
                clamp(root.viewport-y, -top, root.visible-height - bottom)));
        }
    }
    init => {root.show-row(root.active-row);}
    changed active-row => {root.show-row(root.active-row);}
    changed rows => {root.show-row(root.active-row);}
    changed pitch => {root.show-row(root.active-row);}
    changed visible-height => {root.show-row(root.active-row);}
}

export component Panel inherits Window {
    title:"Pixel Cat Rust";
    no-frame:true;always-on-top:true;
    property <bool> pulse:s.kind == 3;
    property <bool> neo:s.kind == 4;
    width:390px;
    height:root.page == 2 || root.compact ? 282px : 462px;
    default-font-family:"Microsoft JhengHei UI";
    background:s.bg;
    in property <Style> s;
    in property <color> frame-bg: s.bg;
    in property <[Entry]> entries;
    in property <[ThemeOption]> themes;
    in property <int> current;
    in property <bool> compact;
    in property <LinkState> link;
    in property <string> clock;
    in property <string> usb:"USB 連線中";
    in property <bool> startup;
    in-out property <int> page:0;
    in-out property <bool> choices:false;
    changed page => { root.choices=false; }
    in-out property <int> editing;
    in-out property <string> draft;
    in-out property <string> caption;
    in-out property <image> preview;
    in-out property <string> notice;
    callback action(int);
    callback select(int);
    callback edit(int);
    callback switch-theme(int);
    Rectangle {width:100%;height:100%;background:root.frame-bg;border-width:1px;border-color:root.s.edge;border-radius:root.pulse ? (root.page == 2 ? 16px : 32px) : 0px;}
    if root.page != 2 : Header {
        x:10px; y:9px; width:parent.width - 20px; height:64px;
        s:root.s; clock:root.clock; status:root.entries[root.current].name; active:root.page == 1;
        settings=>{root.notice=""; root.page=1;}
    }
    if root.page != 2 : Rectangle {
        x:10px; y:82px; width:parent.width - 20px; height:parent.height - 131px;
        grid := StatusScroll {
            width:100%; height:100%; active-row:floor(root.current/3);
            rows:ceil(root.entries.length / 3); pitch:root.compact ? 52px : 112px; gap:9px;
            for item[i] in root.entries: Tile {
                x:mod(i,3) * (grid.visible-width + 10px) / 3;
                y:floor(i/3) * grid.pitch;
                width:(grid.visible-width - 20px) / 3; height:grid.pitch - grid.gap;
                label:item.name; pic:item.pic; photos:!root.compact; selected:i == root.current;
                s:root.s; choice:true; interactive:root.page == 0;
                tap=>{root.select(i);}
                focused=>{grid.show-row(floor(i/3));}
            }
        }
    }
    if root.page != 2 : HorizontalLayout {
        x:10px; y:parent.height - 43px; width:parent.width - 20px; height:35px; spacing:7px;
        Tile {width:101px; s:root.s; icon:"\u{ea37}"; label:"管理狀態"; interactive:root.page == 0; tap=>{root.edit(root.current);}}
        Tile {
            s:root.s; icon:"\u{e88e}"; label:root.usb; interactive:root.page == 0;
            hover-label:root.link == LinkState.online ? "中斷連線" : "重新連線";
            enabled:root.link != LinkState.connecting && root.link != LinkState.stopping;
            tap=>{root.action(2);}
        }
        Tile {width:101px; s:root.s; icon:"\u{e7e8}"; label:"結束程式"; danger:true; interactive:root.page == 0; tap=>{root.action(3);}}
    }

    // Keep the scrim in the same window and consume clicks outside the card.
    if root.page == 1 : Rectangle {
        x:0px; y:0px; width:100%; height:100%; background:root.neo ? #0d20434d : #03071199;
        TouchArea {clicked=>{root.choices=false; root.page=0;} scroll-event(event)=>{return accept;}}
        Rectangle {
            x:parent.width - self.width - 10px; y:min(75px, parent.height - self.height - 10px);
            width:306px; height:root.choices ? 63px + root.themes.length * 33px : 161px;
            background:root.pulse ? #181c25 : root.s.panel;
            border-radius:root.s.rounding * 1px; border-width:1px; border-color:root.s.edge;
            TouchArea {clicked=>{root.choices=false;}}
            Text {x:16px; y:12px; height:37px; text:"造型"; font-weight:600; font-size:14px; color:root.s.fg; vertical-alignment:center;}
            Rectangle {
                x:94px; y:12px; width:198px; height:37px; border-radius:min(15px,root.s.rounding * 1px);
                background:root.neo ? #f7faff : pick.has-hover ? root.s.top.brighter(10%) : root.s.top;
                border-width:1px; border-color:root.choices || pick.has-hover || pick.show-focus ? root.s.accent : root.s.edge;
                Text {x:12px; width:158px; height:100%; text:root.themes[root.s.kind].name; font-size:14px; font-weight:600; color:root.s.fg; vertical-alignment:center; overflow:elide;}
                Glyph {x:168px; width:22px; height:100%; text:root.choices ? "\u{e70e}" : "\u{e70d}"; font-size:12px; color:root.s.fg;}
                pick:=ActionArea {
                    accessible-role:button; accessible-label:"造型 " + root.themes[root.s.kind].name;
                    clicked=>{root.choices=!root.choices;}
                }
            }
            if !root.choices : Rectangle {
                x:0px; y:55px; width:parent.width; height:99px;
                Text {x:16px; y:3px; height:38px; text:"顯示模式"; font-weight:600; font-size:14px; color:root.s.fg; vertical-alignment:center;}
                Tile {x:94px; y:3px; width:96px; height:38px; s:root.s; label:"圖片"; choice:true; selected:!root.compact; tap=>{root.action(10);}}
                Tile {x:196px; y:3px; width:96px; height:38px; s:root.s; label:"文字"; choice:true; selected:root.compact; tap=>{root.action(11);}}
                Rectangle {x:16px; y:52px; width:274px; height:1px; background:root.s.edge;}
                Text {x:16px; y:55px; height:43px; text:"登入時啟動"; color:root.s.fg; font-weight:600; font-size:14px; vertical-alignment:center;}
                Rectangle {
                    x:244px; y:64px; width:46px; height:25px; border-radius:root.s.kind == 1 ? 0px : 13px;
                    background:root.startup ? root.s.accent : root.neo ? #889bb3 : root.s.edge;
                    border-width:1px; border-color:toggle.has-hover || toggle.show-focus ? root.s.fg : transparent;
                    Rectangle {
                        width:toggle.down ? 22px : 19px; height:19px; x:root.startup ? parent.width - self.width - 3px : 3px; y:3px;
                        border-radius:root.s.kind == 1 ? 0px : 10px; background:root.startup && !root.neo ? #142320 : #ffffff;
                        animate x {duration:120ms;}
                    }
                }
                toggle:=ActionArea {
                    x:12px; y:55px; width:280px; height:43px;
                    accessible-role:switch; accessible-label:"登入時啟動"; accessible-checked:root.startup;
                    clicked=>{root.action(12);}
                }
            }
            if root.choices : Rectangle {
                x:10px; y:55px; width:286px; height:root.themes.length * 33px;
                for t[k] in root.themes : Rectangle {
                    x:0px; y:k * 33px; width:286px; height:32px; border-radius:min(12px,root.s.rounding * 1px);
                    background:k == root.s.kind ? root.s.active : choose.has-hover ? (root.neo ? #f7faff : root.s.top) : transparent;
                    property <color> ink:k != root.s.kind ? root.s.fg : root.neo ? root.s.accent :
                        root.pulse || root.s.kind == 0 ? #12251c : root.s.fg;
                    Rectangle {
                        x:10px; y:7px; width:24px; height:18px; border-radius:min(8px,t.radius * 1px);
                        background:t.surface; border-width:1px; border-color:#8896af88;
                        Rectangle {x:5px; y:6px; width:14px; height:6px; border-radius:min(3px,t.radius * 1px); background:t.tint;}
                    }
                    Text {x:45px; height:32px; vertical-alignment:center; text:t.name; font-size:14px; font-weight:k == root.s.kind ? 700 : 500; color:parent.ink;}
                    if k == root.s.kind : Glyph {x:254px; width:20px; height:32px; text:"\u{e73e}"; color:parent.ink;}
                    border-width:1px; border-color:choose.show-focus ? root.s.fg : transparent;
                    choose:=ActionArea {
                        accessible-role:button; accessible-label:t.name; accessible-checkable:true; accessible-checked:k == root.s.kind;
                        clicked=>{root.choices=false; root.switch-theme(k);}
                    }
                }
            }
        }
    }

    if root.page == 2 : Rectangle {
        x:10px; y:7px; width:parent.width - 20px; height:39px;
        border-radius:min(15px,root.s.rounding * 1px); background:root.pulse ? root.s.top : root.s.panel;
        Text {x:10px; width:90px; height:100%; vertical-alignment:center; font-size:18px; font-weight:700; color:root.neo ? root.s.fg : root.s.accent; text:"管理狀態";}
        Text {
            x:96px; width:189px; height:100%; vertical-alignment:center; font-size:13px;
            color:root.notice == "" ? root.s.muted : root.s.fg; wrap:char-wrap; overflow:elide;
            text:root.notice != "" ? root.notice : root.editing < 0 ? "新增狀態" : (root.editing + 1) + " / " + root.entries.length;
        }
        Tile {x:289px; y:2px; width:76px; height:35px; s:root.s; icon:"\u{e72b}"; label:"返回"; tap=>{root.notice=""; root.page=0;}}
    }
    if root.page == 2 : Rectangle {
        x:10px; y:52px; width:parent.width - 20px; height:222px;
        list := StatusScroll {
            x:0px; y:0px; width:132px; height:182px;
            active-row:root.editing; rows:root.entries.length; pitch:37px; gap:4px;
            for item[j] in root.entries:Tile {
                y:j * list.pitch; width:list.visible-width; height:list.pitch - list.gap;
                label:item.name; selected:root.editing == j; choice:true; s:root.s; tap=>{root.edit(j);} focused=>{list.show-row(j);}
            }
        }
        Tile {x:0px; y:187px; width:132px; height:35px; label:"新增狀態"; icon:"\u{e710}"; s:root.s; tap=>{root.edit(-1);}}
        VerticalLayout {
            x:144px; y:0px; width:226px; height:222px; spacing:3px;
            HorizontalLayout {
                spacing:8px; height:48px;
                Rectangle {
                    width:76px;
                    if root.preview.width > 0 : Image {source:root.preview; width:100%; height:100%; image-fit:contain;}
                    if root.preview.width == 0 : Glyph {width:100%; height:100%; text:"\u{e8b9}"; color:root.s.muted; font-size:23px;}
                }
                Tile {s:root.s; label:"選擇圖片"; icon:"\u{e8b9}"; tap=>{root.action(20);}}
            }
            Text {height:16px; font-size:13px; font-weight:600; text:"狀態名稱"; color:root.s.muted;}
            Field {s:root.s; value <=> root.draft; hint:"輸入名稱";}
            Text {height:16px; font-size:13px; font-weight:600; text:"螢幕顯示文字"; color:root.s.muted;}
            Field {s:root.s; value <=> root.caption; hint:"留空時顯示狀態名稱";}
            HorizontalLayout {spacing:7px;
                Tile {s:root.s; label:"上移"; icon:"\u{e74a}"; enabled:root.editing > 0; tap=>{root.action(21);}}
                Tile {s:root.s; label:"下移"; icon:"\u{e74b}"; enabled:root.editing >= 0 && root.editing + 1 < root.entries.length; tap=>{root.action(22);}}
            }
            HorizontalLayout {spacing:7px;
                Tile {s:root.s; label:"刪除"; icon:"\u{e74d}"; enabled:root.editing >= 0 && root.entries.length > 1; danger:true; tap=>{root.action(23);}}
                Tile {s:root.s; label:"儲存"; icon:"\u{e74e}"; primary:true; tap=>{root.action(24);}}
            }
        }
    }
}
}
