slint::slint! {
import {ScrollView} from "std-widgets.slint";
export struct Style {
    bg: color, panel: color, edge: color, fg: color, muted: color, accent: color,
    secondary: color, top: color, active: color, rounding: float, kind: int
}
export struct ThemeOption {name:string, surface:color, tint:color, radius:float}
export struct Entry { name:string, pic:image }
export enum LinkState { offline, connecting, online, stopping }

export global HaloArt {
    in property <image> wall;
    in property <image> hero;
    in property <image> round;
    in property <image> key;
    in property <image> lit;
    in property <image> photo;
    in property <image> selected-photo;
    in property <image> dialog;
    in property <image> menu;
    in property <image> dial;
    in-out property <int> second: -1;
}

component Glyph inherits Text {
    font-family:"Segoe MDL2 Assets";
    font-size:15px;
    horizontal-alignment:center;
    vertical-alignment:center;
    accessible-role:none;
}

export global SkinArt {
    pure callback outline(int, bool, bool) -> image;
    in-out property <int> kind:-1;
    in-out property <int> last-tick:-1;
    in property <int> second;
    in property <image> wall;
    in property <image> hero;
    in property <image> motion;
    in property <image> button;
    in property <image> lit;
    in property <image> photo;
    in property <image> active-photo;
    in property <image> raised;
    in property <image> sunken;
    in property <image> raised-photo;
    in property <image> sunken-photo;
    in property <image> pick-inset;
    in property <image> option-inset;
    in property <image> gear-inset;
}

component Field inherits Rectangle {
    in property <Style> s;
    in-out property <string> value <=> input.text;
    in property <string> hint;
    height:30px;
    clip:true;
    background:s.bg;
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
    out property <bool> held: self.enabled && (keys-held || (self.pressed && self.has-hover));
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

    property <bool> halo:s.kind == 4;
    property <bool> block:s.kind == 1;
    property <bool> wild:s.kind == 2;
    property <bool> down:selected || area.held;
    property <bool> lit:selected || primary;
    property <bool> over:area.has-hover && enabled && interactive;
    callback focused();
    property <color> ink:danger ? (s.kind == 8 ? #961439 : #ffb2ba) :
        s.kind == 8 && lit ? #203517 : s.kind == 7 && lit ? #0a3348 : s.kind >= 5 ? (lit ? #ffffff : s.fg) :
        halo ? (lit ? #f1eaff : s.fg) :
        primary ? (block || wild ? s.fg : #13251f) : selected ? (block || wild ? s.fg : #11281f) : s.fg;
    opacity:enabled ? 1 : 0.50;
    if root.halo : Image {
        width:100%; height:100%; image-fit:fill;
        source:root.photos ? (root.lit ? HaloArt.selected-photo : HaloArt.photo) :
            root.lit ? HaloArt.lit : HaloArt.key;

    }
    if !root.halo : Image {
        width:100%; height:100%; image-fit:fill;
        source:root.photos ? (root.lit ? SkinArt.active-photo : SkinArt.photo) :
            root.lit ? SkinArt.lit : SkinArt.button;

    }

    Image {
        width:100%; height:100%; image-fit:fill;
        source:root.photos ? (root.down ? SkinArt.sunken-photo : SkinArt.raised-photo) :
            (root.down ? SkinArt.sunken : SkinArt.raised);
    }
    property <length> photo-inset:root.halo ? 11px : root.s.kind == 7 || root.s.kind == 3 ? 10px : 8px;
    if root.photos && root.pic.width > 0 : Image {
        source:root.pic; x:root.photo-inset; y:root.photo-inset + (root.down ? 1px : 0px); width:parent.width - 2*self.x;
        height:parent.height - 30px - root.photo-inset; image-fit:contain;
    }
    if root.photos && root.pic.width == 0 : Glyph {
        text:"\u{e8b9}"; color:root.ink; opacity:0.63; font-size:26px;
        width:parent.width; y:8px; height:parent.height - 36px;
    }

    // Put the check beside the caption, never on top of a photo or a long name.
    property <string> mark:root.choice && root.selected ? "\u{e73e}" : root.icon;
    property <length> indent:choice ? 0px : mark == "" ? 0px : 20px;
    property <length> pad:root.photos ? max(10px,root.photo-inset) : root.choice ? 8px : 6px;
    Rectangle {
        x:root.pad; width:parent.width - self.x*2; clip:true;
        y:(root.photos ? parent.height - 29px : 0px) + (root.down ? 1px : 0px);
        height:root.photos ? 25px : parent.height;
        property <length> group-width:min(self.width, caption.preferred-width + root.indent);
        property <bool> narrow:root.choice && root.selected && self.width - self.group-width < 34px;
        if root.mark != "" : Glyph {
            x:root.choice ? max(0px,(parent.width - parent.group-width)/2 - 17px) : (parent.width - parent.group-width)/2; width:15px; height:parent.height;
            color:root.halo && !root.danger ? (root.lit ? #dacaff : root.s.secondary) :
                root.wild && !root.danger ? root.s.secondary : root.block && root.selected ? root.s.accent : root.ink;
            font-size:14px; text:root.mark;
        }
        caption := Text {
            x:parent.narrow ? 17px : (parent.width - parent.group-width)/2 + root.indent;
            width:max(0px, parent.narrow ? parent.width - 17px : parent.group-width - root.indent); height:parent.height;
            color:root.ink;
            text:root.over && root.hover-label != "" ? root.hover-label : root.label;
            font-size:root.choice && !root.photos && self.text.character-count < 6 ? 16px : 14px;
            font-weight:root.choice || root.lit || root.block ? 700 : 600;
            horizontal-alignment:center; vertical-alignment:center; overflow:elide;
        }
    }
    if root.over || area.show-focus : Image {
        width:100%; height:100%; image-fit:fill;
        opacity:area.show-focus ? 1 : root.down ? 0.22 : 0.65;
        source:SkinArt.outline(root.s.kind, root.photos, area.show-focus);
    }
    area := ActionArea { enabled:root.enabled && root.interactive; clicked => {root.tap();} focused => {root.focused();} }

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

component HaloHeader inherits Rectangle {
    in property <Style> s;
    in property <string> status;
    in property <string> clock;
    in property <bool> active;
    callback settings();
    Image {width:100%; height:100%; source:HaloArt.hero; image-fit:fill;}
    CatMark {x:19px; y:34px; fill:root.s.secondary; ink:root.s.panel;}
    Text {
        x:43px; y:31px; height:18px; vertical-alignment:center;
        text:"PIXEL CAT"; color:root.s.muted;
        font-family:"Segoe UI"; font-size:11px; font-weight:700; letter-spacing:1.1px;
    }
    Text {
        x:18px; y:51px; width:105px; height:34px;
        text:root.status; color:root.s.fg; font-weight:700;
        font-size:root.status.character-count > 4 ? 16px : 22px;
        vertical-alignment:center; overflow:elide;
    }
    Rectangle {
        x:19px; y:95px; width:79px; height:4px; border-radius:2px; background:#10121a;
        Rectangle {
            x:0px; y:0px; width:4px + 71px * max(0,HaloArt.second) / 59; height:4px;
            border-radius:2px; background:#a68ae9;
            Rectangle {
                x:parent.width - 10px; y:-8px; width:20px; height:20px;
                border-radius:10px; background:#9f71ff25;
            }
            Rectangle {
                x:parent.width - 5px; y:-3px; width:10px; height:10px;
                border-color:#dfd1ff; border-width:2px; border-radius:5px; background:#895cea;
            }
        }
    }
    Image { x:121px; y:3px; width:128px; height:128px; source:HaloArt.dial; }
    Text {
        x:126px; width:118px; y:46px; height:30px; horizontal-alignment:center;
        text:root.clock; color:#f6f4ff; font-family:"Segoe UI"; font-size:18px;
        vertical-alignment:center; font-weight:600;
    }
    Glyph { x:172px; y:76px; width:26px; height:17px; font-size:14px; text:"\u{e916}"; color:root.s.secondary; }
    Rectangle {
        x:278px; y:19px; width:67px; height:96px;
        Image { x:8px; y:10px; width:50px; height:50px; source:HaloArt.round; }
        Rectangle {
            x:11px; y:13px; width:44px; height:44px; border-radius:22px;
            border-width:1px; border-color:gear.has-hover || gear.show-focus || root.active ? root.s.accent : transparent;
            background:transparent;
            if gear.held || root.active : Image { width:100%; height:100%; source:SkinArt.gear-inset; image-fit:fill; }
            Glyph {width:100%; height:100%; text:"\u{e713}"; color:gear.has-hover ? root.s.accent : root.s.fg; font-size:21px;}
        }
        Text {y:64px; height:20px; width:100%; horizontal-alignment:center; text:"設定"; color:root.s.muted; font-size:13px;}
        gear:=ActionArea { accessible-role:button; accessible-label:"設定"; enabled:!root.active; clicked=>{root.settings();} }
    }
}


component Header inherits Rectangle {
    in property <Style> s;
    in property <string> status;
    in property <string> clock;
    in property <bool> active;
    callback settings();
    private property <bool> classic:s.kind == 0;
    private property <bool> block:s.kind == 1;
    private property <bool> wild:s.kind == 2;
    private property <bool> pulse:s.kind == 3;
    private property <bool> race:s.kind == 6;
    private property <bool> retro:s.kind == 8;
    private property <bool> glass:s.kind == 7;
    private property <length> inset-x: retro ? 45px : wild || race ? 110px : pulse ? 22px : 15px;
    Image { source:SkinArt.hero; width:100%; height:100%; image-fit:fill; }
    if root.wild || root.race : Image {
        x:9px; y:4px; width:92px; height:92px; source:SkinArt.motion;
    }
    if root.pulse : Image {
        x:16px; y:53px; width:338px; height:44px; source:SkinArt.motion; image-fit:fill;
    }
    if !root.wild && !root.pulse && !root.race : CatMark {
        x:root.inset-x; y:12px;
        fill:root.retro ? #263e21 : root.s.accent;
        ink:root.retro ? #b2cd74 : root.s.bg;
    }
    if root.pulse : Rectangle {
        x:root.inset-x; y:10px; width:28px; height:19px;
        for i in 5 : Rectangle {
            x:i*5px; y:(parent.height - self.height)/2; width:3px;
            height:5px + mod(i*7 + SkinArt.second,13)*1px;
            border-radius:1.5px; background:i < 3 ? #68dfc3 : #71ccff;
        }
    }
    Text {
        x:root.inset-x + (root.wild || root.race ? 0px : root.pulse ? 31px : 25px);
        y:10px; height:18px; vertical-alignment:center;
        text:root.race ? "PIXEL  /  GT" : "PIXEL CAT"; color:root.retro ? #263d21 : root.s.kind == 5 ? #adc6e6 : root.race ? #ff735d : root.wild ? root.s.secondary : root.block ? #ffdf94 : root.pulse ? #6bf0cb : root.s.muted;
        font-family:root.wild ? "Georgia" : root.block || root.classic ? "Consolas" : "Segoe UI";
        font-size:12px; font-weight:700; letter-spacing:root.wild ? 2.6px : 1.4px;
    }
    Text {
        x:root.inset-x - 1px; y:root.pulse ? 26px : 27px;
        height:32px; width:root.pulse ? 127px : root.wild ? 173px : root.retro ? 138px : 146px;
        text:root.status; overflow:elide; vertical-alignment:center;
        font-weight:700; color:root.retro ? #263d21 : root.wild ? #fff3d0 : root.s.fg;
        font-size:root.status.character-count > 5 ? 18px : 23px;
    }
    Text {
        x:root.pulse ? 155px : root.inset-x;
        y:root.pulse ? 17px : root.wild ? 60px : 55px;
        width:root.pulse ? 133px : 140px; height:31px;
        horizontal-alignment:root.pulse ? center : left;
        vertical-alignment:center; text:root.clock;
        color:root.retro ? #263d21 : root.wild ? #eac481 : root.s.accent;
        font-family:root.wild ? "Georgia" : root.pulse || root.glass || root.s.kind == 5 ? "Segoe UI" : "Consolas";
        font-size:root.pulse ? 26px : 23px;
        font-weight:root.wild ? 400 : 600;
    }
    if root.race : Text {
        text:"SEC"; color:#ff9581; x:34px; y:62px; width:42px; horizontal-alignment:center; font-size:10px; font-weight:700;
    }
    if root.s.kind == 5 : Rectangle {
        x:15px; y:87px; width:104px; height:2px; border-radius:1px; background:#294260;
        Rectangle {x:0px; width:parent.width*(SkinArt.second+1)/60; height:2px; border-radius:1px; background:#ffbe83;}
    }
    if root.classic : Rectangle {
        x:15px; y:86px; height:4px; width:120px;
        for i in 30 : Rectangle {
            x:i*4px; width:3px; height:4px;
            background:i*2 <= SkinArt.second ? #b4f78c : #344864;
        }
    }
    if root.block : Rectangle {
        x:12px; y:85px; width:346px; height:10px; background:#16180f;
        for i in 20 : Rectangle {
            x:3px + i*17px; y:2px; width:15px; height:6px;
            background:i*3 <= SkinArt.second ? #85cf36 : #3b4234;
            Rectangle {y:0px; height:2px; background:i*3 <= SkinArt.second ? #dcff87 : #59614c;}
        }
    }
    Tile {
        x:root.pulse ? 298px : 288px; y:root.wild || root.glass || root.s.kind == 5 ? 26px : 10px;
        width:root.pulse ? 52px : 74px; height:root.pulse ? 44px : 43px;
        s:root.s; label:root.pulse ? "" : "設定"; icon:"\u{e713}"; interactive:!root.active;
        accessible-label:"設定";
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
    width:390px;
    property <bool> halo:s.kind == 4;
    property <length> extra:page == 2 ? 0px : halo ? 70px : 36px;
    out property <float> panel-height: (page == 2 || compact ? 282 : 462) + extra / 1px;
    height:root.panel-height * 1px;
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
    Image {width:100%; height:100%; source:root.halo ? HaloArt.wall : SkinArt.wall; image-fit:fill;}
    if root.page != 2 && root.halo : HaloHeader {
        x:10px; y:9px; width:parent.width - 20px; height:134px;
        s:root.s; clock:root.clock; status:root.entries[root.current].name; active:root.page == 1;
        settings=>{root.notice=""; root.page=1;}
    }
    if root.page != 2 && !root.halo : Header {
        x:10px; y:9px; width:parent.width - 20px; height:100px;
        s:root.s; clock:root.clock; status:root.entries[root.current].name; active:root.page == 1;
        settings=>{root.notice=""; root.page=1;}
    }
    if root.page != 2 : Rectangle {
        x:10px; y:82px + root.extra; width:parent.width - 20px; height:parent.height - 131px - root.extra;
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
        x:0px; y:0px; width:100%; height:100%; background:#03071199;
        TouchArea {clicked=>{root.choices=false; root.page=0;} scroll-event(event)=>{return accept;}}
        Rectangle {
            x:parent.width - self.width - 10px; y:min(75px, parent.height - self.height - 10px);
            width:root.choices ? 358px : 306px; height:root.choices ? 63px + ceil(root.themes.length/2) * 33px : 161px;
            background:root.halo ? transparent : root.pulse ? #181c25 : root.s.panel;
            border-radius:root.s.rounding * 1px; border-width:1px; border-color:root.s.edge;
            if root.halo : Image {
                x:-3px; y:-3px; width:parent.width + 6px; height:parent.height + 6px;
                source:root.choices ? HaloArt.menu : HaloArt.dialog; image-fit:fill;
            }
            TouchArea {clicked=>{root.choices=false;}}
            Text {x:16px; y:12px; height:37px; text:"造型"; font-weight:600; font-size:14px; color:root.s.fg; vertical-alignment:center;}
            Rectangle {
                x:parent.width - self.width - 14px; y:12px; width:198px; height:37px; border-radius:min(15px,root.s.rounding * 1px);
                background:pick.has-hover ? root.s.top.brighter(10%) : root.s.top;
                if root.choices || pick.held : Image { width:100%; height:100%; source:SkinArt.pick-inset; image-fit:fill; }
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
                    background:root.halo ? (root.startup ? #51447a : #12131b) : root.startup ? root.s.accent : root.s.edge;
                    border-width:1px; border-color:toggle.has-hover || toggle.show-focus ? root.s.fg : transparent;
                    Rectangle {
                        width:19px; height:19px; x:root.startup ? parent.width - self.width - 3px : 3px; y:3px;
                        border-radius:root.s.kind == 1 ? 0px : 10px;
                        background:root.halo ? (root.startup ? #c8b5ff : #777e94) : root.startup && root.s.kind != 8 ? #142320 : #ffffff;
                    }
                }
                toggle:=ActionArea {
                    x:12px; y:55px; width:280px; height:43px;
                    accessible-role:switch; accessible-label:"登入時啟動"; accessible-checked:root.startup;
                    clicked=>{root.action(12);}
                }
            }
            if root.choices : Rectangle {
                x:10px; y:55px; width:338px; height:ceil(root.themes.length/2) * 33px;
                for t[k] in root.themes : Rectangle {
                    x:mod(k,2)*170px; y:floor(k/2)*33px; width:168px; height:32px; border-radius:min(12px,root.s.rounding * 1px);
                    background:k == root.s.kind ? root.s.active : choose.has-hover ? root.s.top : transparent;
                    if k == root.s.kind || choose.held : Image { width:100%; height:100%; source:SkinArt.option-inset; image-fit:fill; }
                    property <color> ink:k != root.s.kind ? root.s.fg :
                        root.pulse || root.s.kind == 0 || root.s.kind == 7 ? #12251c : root.s.fg;
                    Rectangle {
                        x:6px; y:7px; width:24px; height:18px; border-radius:min(8px,t.radius * 1px);
                        background:t.surface; border-width:1px; border-color:#8896af88;
                        Rectangle {x:5px; y:6px; width:14px; height:6px; border-radius:min(3px,t.radius * 1px); background:t.tint;}
                    }
                    Text {x:36px; width:108px; height:32px; vertical-alignment:center; text:t.name; font-size:13px; overflow:elide; font-weight:k == root.s.kind ? 700 : 500; color:parent.ink;}
                    if k == root.s.kind : Glyph {x:148px; width:18px; height:32px; text:"\u{e73e}"; color:parent.ink;}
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
        Text {x:10px; width:90px; height:100%; vertical-alignment:center; font-size:18px; font-weight:700; color:root.s.accent; text:"管理狀態";}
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
