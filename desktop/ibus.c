#include <ibus.h>
#include <linux/input-event-codes.h>
#include <stdio.h>
#define NAME "keyboard-test"
typedef struct { IBusEngine parent; gboolean sensitive, fresh, focused; guint shift, held_slot; gboolean tab_down, shifted_letter; gint64 shift_time; } Keyboard;
typedef IBusEngineClass KeyboardClass;
G_DEFINE_TYPE(Keyboard, keyboard, IBUS_TYPE_ENGINE)
extern int dispatch(IBusEngine *, guint, const char *, guint, guint);
static int send_key(IBusEngine *e,guint key) {
    IBusText *text=NULL;
    guint cursor=0,anchor=0;
    if(key && key!=266 && !((Keyboard *)e)->sensitive && (e->client_capabilities & IBUS_CAP_SURROUNDING_TEXT))
        ibus_engine_get_surrounding_text(e,&text,&cursor,&anchor);
    // 只允許在客戶端已回報提交後的狀態時刪除，不能只靠 IBus 快取。
    if (!((Keyboard *)e)->fresh) text=NULL;
    return dispatch(e,key,text?text->text:NULL,cursor,anchor);
}
static void enable(IBusEngine *e){
    guint purpose=0,hints=0;
    ibus_engine_get_content_type(e,&purpose,&hints);
    if(!((Keyboard *)e)->sensitive && purpose!=IBUS_INPUT_PURPOSE_PASSWORD && purpose!=IBUS_INPUT_PURPOSE_PIN && !(hints&IBUS_INPUT_HINT_PRIVATE)) ibus_engine_get_surrounding_text(e,NULL,NULL,NULL);
}
static void surrounding(IBusEngine *e,IBusText *t,guint cursor,guint anchor){
    if (((Keyboard *)e)->sensitive) return;
    IBUS_ENGINE_CLASS(keyboard_parent_class)->set_surrounding_text(e,t,cursor,anchor);
    ((Keyboard *)e)->fresh=TRUE;
    dispatch(e,267,t->text,cursor,anchor);
}
void render(IBusEngine *e, int del, const char *commit, const char *preedit, guint cursor,
            const char *const *items, guint count, guint highlight, guint hints) {
    // 先結束舊組字再提交，避免客戶端把下一個字母當成前次提交的一部分。
    if (*commit || !*preedit) ibus_engine_update_preedit_text(e, ibus_text_new_from_string(""), 0, FALSE);
    if(*commit) ((Keyboard *)e)->fresh=FALSE;
    if(del) ibus_engine_delete_surrounding_text(e,-1,1);
    if (*commit) ibus_engine_commit_text(e, ibus_text_new_from_string(commit));
    if (*preedit) ibus_engine_update_preedit_text(e, ibus_text_new_from_string(preedit), cursor, TRUE);
    if (count) {
        IBusLookupTable *table = ibus_lookup_table_new(5, 0, TRUE, FALSE);
        ibus_lookup_table_set_orientation(table, IBUS_ORIENTATION_HORIZONTAL);
        for (guint i=0; i<count; ++i) {
            if (hints & 1) {
                char label[32];
                gboolean tab = !i && (hints & 2);
                if (hints & 4) g_snprintf(label,sizeof label,"%sShift+%u",tab ? "Tab/" : "",i+1);
                else g_strlcpy(label,tab ? "Tab" : "·",sizeof label);
                ibus_lookup_table_append_label(table,ibus_text_new_from_string(label));
            }
            ibus_lookup_table_append_candidate(table, ibus_text_new_from_string(items[i]));
        }
        ibus_lookup_table_set_cursor_pos(table, highlight);
        ibus_engine_update_lookup_table(e, table, TRUE);
    } else ibus_engine_hide_lookup_table(e);

}
// GTK 可能到首鍵後才送周邊文字。每次取得焦點先按欄位用途要求更新。
static void focus_in(IBusEngine *e){ ((Keyboard *)e)->focused=TRUE; enable(e); }
static void clear(IBusEngine *e) { Keyboard *self=(Keyboard *)e; self->shift=0;self->held_slot=0;self->tab_down=FALSE;self->shifted_letter=FALSE;self->fresh=FALSE; send_key(e,0); }
static void focus_out(IBusEngine *e){ ((Keyboard *)e)->focused=FALSE; clear(e); }
static void content(IBusEngine *e,guint purpose,guint hints) {
    Keyboard *self=(Keyboard *)e;
    self->sensitive=purpose==IBUS_INPUT_PURPOSE_PASSWORD || purpose==IBUS_INPUT_PURPOSE_PIN || (hints&IBUS_INPUT_HINT_PRIVATE);
    if (self->sensitive) clear(e);
}
// keyboard-test.xml 指定 us。只取未修飾的主列鍵；符號由客戶端的 keyval 決定。
static guint digit_slot(guint code) {
    static IBusKeymap *layout;
    if (!code || code>G_MAXUINT16) return 0;
    if (!layout) layout=ibus_keymap_get("us");
    if (!layout) return 0;
    guint base=ibus_keymap_lookup_keysym(layout,code,0);
    return base>=IBUS_KEY_1 && base<=IBUS_KEY_5 ? base-IBUS_KEY_0 : 0;
}
// Ubuntu XKB 可把 F13/F14 映成多媒體鍵。只接受相符的 evdev 或 XKB (+8) 位置。
static guint function_key(guint key, guint code) {
    if (key == IBUS_KEY_Tools && (code == KEY_F13 || code == KEY_F13 + 8))
        return IBUS_KEY_F13;
    if (key == IBUS_KEY_Launch5 && (code == KEY_F14 || code == KEY_F14 + 8))
        return IBUS_KEY_F14;
    return key;
}
static gboolean process(IBusEngine *e,guint key,guint code,guint state) {
    Keyboard *self=(Keyboard *)e;
    if (self->sensitive || !self->focused) return FALSE;
    guint modifiers=IBUS_CONTROL_MASK|IBUS_MOD1_MASK|IBUS_MOD3_MASK|IBUS_MOD4_MASK|IBUS_MOD5_MASK|IBUS_SUPER_MASK|IBUS_META_MASK|IBUS_HYPER_MASK;
    gboolean release=state & IBUS_RELEASE_MASK;
    if(key==IBUS_KEY_Shift_L || key==IBUS_KEY_Shift_R){
        self->shifted_letter=FALSE;
        if(release){
            gboolean toggle=self->shift==key && !(state&modifiers) && g_get_monotonic_time()-self->shift_time<500000;
            self->shift=0;
            if(toggle) send_key(e,268);
        }else {
            self->shift=(self->shift||state&(modifiers|IBUS_SHIFT_MASK))?G_MAXUINT:key;
            self->shift_time=g_get_monotonic_time();
        }
        return FALSE;
    }
    self->shift=0;
    if(release){
        if (self->held_slot==code) self->held_slot=0;
        if (key==IBUS_KEY_Tab) self->tab_down=FALSE;
        return FALSE;
    }
    // 字母放開不代表 Shift 已放開。只讓同一次 Shift 的下一個 Space
    // 結束全大寫組字；獨立 Shift+Space 及其他修飾鍵仍由客戶端處理。
    gboolean rollover=self->shifted_letter;
    self->shifted_letter=FALSE;
    if (state & modifiers) {send_key(e,266);return FALSE;}
    if (self->held_slot && self->held_slot==code) return TRUE;
    if (state&IBUS_SHIFT_MASK) {
        if(key==IBUS_KEY_space && rollover && send_key(e,276)) return TRUE;
        if(key==IBUS_KEY_Tab || key==IBUS_KEY_ISO_Left_Tab || key==IBUS_KEY_space || (key>=IBUS_KEY_Home && key<=IBUS_KEY_Begin)) {send_key(e,266);return FALSE;}
        guint slot=digit_slot(code);
        if(slot && send_key(e,260+slot)){self->held_slot=code;return TRUE;}
        if(key>=IBUS_KEY_0 && key<=IBUS_KEY_9) return send_key(e,275);
        if(!ibus_keyval_to_unicode(key)||key<=32||(key>=IBUS_KEY_BackSpace && key<0x10000)){send_key(e,266);return FALSE;}
    }
    key = function_key(key, code);
    if (key==IBUS_KEY_F13) return send_key(e,260);
    if (key==IBUS_KEY_F14) return FALSE;
    switch(key) {
    case IBUS_KEY_Tab:
        if(self->tab_down) return TRUE;
        self->tab_down=send_key(e,9);
        return self->tab_down;
    case IBUS_KEY_space: return send_key(e,32);
    case IBUS_KEY_Return: case IBUS_KEY_KP_Enter: return send_key(e,13);
    case IBUS_KEY_Escape: return send_key(e,27);
    case IBUS_KEY_BackSpace: return send_key(e,8);
    case IBUS_KEY_Left: return send_key(e,256);
    case IBUS_KEY_Right: return send_key(e,257);
    case IBUS_KEY_Up: return send_key(e,258);
    case IBUS_KEY_Down: return send_key(e,259);
    default: {
        if(key>=33 && key<=126) {
            gboolean handled=send_key(e,key);
            self->shifted_letter=handled && (state & IBUS_SHIFT_MASK) && g_ascii_isupper(key);
            return handled;
        }
        gunichar u=ibus_keyval_to_unicode(key);
        if(u>127 && g_unichar_ispunct(u)) return send_key(e,0x10000+u);
        if(key!=IBUS_KEY_Shift_L && key!=IBUS_KEY_Shift_R) send_key(e,266);
        return FALSE;
    }
    }
}
static void clicked(IBusEngine *e,guint index,guint button,guint state){
    Keyboard *self=(Keyboard *)e; self->shift=0; self->shifted_letter=FALSE;
    if(button==1 && index<5 && !self->sensitive && self->focused) send_key(e,270+index);
}
static void keyboard_init(Keyboard *self) { self->sensitive=FALSE; }
static void keyboard_class_init(KeyboardClass *c) {
    c->candidate_clicked=clicked; c->enable=enable; c->set_surrounding_text=surrounding;
    c->process_key_event=process;
    c->focus_in=focus_in; c->focus_out=focus_out; c->reset=clear; c->disable=clear;
    c->set_content_type=content;
}
int run_bus(int installed) {
    ibus_init();
    IBusBus *bus=ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) return 1;
    g_signal_connect(bus,"disconnected",G_CALLBACK(ibus_quit),NULL);
    IBusFactory *factory=ibus_factory_new(ibus_bus_get_connection(bus));
    ibus_factory_add_engine(factory,NAME,keyboard_get_type());
    if (installed) {
        if (ibus_bus_request_name(bus,"org.freedesktop.IBus.KeyboardTest",IBUS_BUS_NAME_FLAG_DO_NOT_QUEUE)!=IBUS_BUS_REQUEST_NAME_REPLY_PRIMARY_OWNER) return 1;
        ibus_main();
        return 0;
    }
    IBusComponent *component=ibus_component_new("org.freedesktop.IBus.KeyboardTest","Keyboard Test","1","","","","","");
    ibus_component_add_engine(component,ibus_engine_desc_new(NAME,"Keyboard Test","Test","zh","","","","us"));
    if (!ibus_bus_register_component(bus,component)) return 1;
    puts("ready"); fflush(stdout);
    ibus_main();
    return 0;
}
