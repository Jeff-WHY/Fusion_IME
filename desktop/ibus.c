#include <ibus.h>
#include <stdio.h>
#define NAME "keyboard-test"
typedef struct { IBusEngine parent; gboolean sensitive, fresh, focused; guint shift; } Keyboard;
typedef IBusEngineClass KeyboardClass;
G_DEFINE_TYPE(Keyboard, keyboard, IBUS_TYPE_ENGINE)
extern int dispatch(IBusEngine *, guint, const char *, guint, guint);
static int send_key(IBusEngine *e,guint key) {
    IBusText *text=NULL;
    guint cursor=0,anchor=0;
    if(key && key!=266 && !((Keyboard *)e)->sensitive && (e->client_capabilities & IBUS_CAP_SURROUNDING_TEXT))
        ibus_engine_get_surrounding_text(e,&text,&cursor,&anchor);
    // 只允許在客戶端已回報提交後的狀態時刪除，不能只靠 IBus 快取。
    if ((key>=0x10000 || (key>=33 && key<=126 && !g_ascii_isalnum(key))) && !((Keyboard *)e)->fresh) text=NULL;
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
            const char *const *items, guint count, guint highlight) {
    // 先結束舊組字再提交，避免客戶端把下一個字母當成前次提交的一部分。
    if (*commit || !*preedit) ibus_engine_update_preedit_text(e, ibus_text_new_from_string(""), 0, FALSE);
    if(*commit) ((Keyboard *)e)->fresh=FALSE;
    if(del) ibus_engine_delete_surrounding_text(e,-1,1);
    if (*commit) ibus_engine_commit_text(e, ibus_text_new_from_string(commit));
    if (*preedit) ibus_engine_update_preedit_text(e, ibus_text_new_from_string(preedit), cursor, TRUE);
    if (count) {
        IBusLookupTable *table = ibus_lookup_table_new(5, 0, TRUE, FALSE);
        ibus_lookup_table_set_orientation(table, IBUS_ORIENTATION_HORIZONTAL);
        for (guint i=0; i<count; ++i)
            ibus_lookup_table_append_candidate(table, ibus_text_new_from_string(items[i]));
        ibus_lookup_table_set_cursor_pos(table, highlight);
        ibus_engine_update_lookup_table(e, table, TRUE);
    } else ibus_engine_hide_lookup_table(e);

}
static void focus_in(IBusEngine *e){ ((Keyboard *)e)->focused=TRUE; }
static void clear(IBusEngine *e) { ((Keyboard *)e)->shift=0; ((Keyboard *)e)->fresh=FALSE; send_key(e,0); }
static void focus_out(IBusEngine *e){ ((Keyboard *)e)->focused=FALSE; clear(e); }
static void content(IBusEngine *e,guint purpose,guint hints) {
    Keyboard *self=(Keyboard *)e;
    self->sensitive=purpose==IBUS_INPUT_PURPOSE_PASSWORD || purpose==IBUS_INPUT_PURPOSE_PIN || (hints&IBUS_INPUT_HINT_PRIVATE);
    if (self->sensitive) clear(e);
}
static gboolean process(IBusEngine *e,guint key,guint code,guint state) {
    Keyboard *self=(Keyboard *)e;
    if(self->sensitive) return FALSE;
    guint modifiers=IBUS_CONTROL_MASK|IBUS_MOD4_MASK|IBUS_SUPER_MASK|IBUS_META_MASK|IBUS_HYPER_MASK|IBUS_MOD1_MASK;
    if(key==IBUS_KEY_Shift_L || key==IBUS_KEY_Shift_R){
        if(state & IBUS_RELEASE_MASK){
            gboolean toggle=self->shift==key && !(state&modifiers);
            self->shift=0;
            if(toggle) send_key(e,268);
        }else self->shift=(self->shift||state&(modifiers|IBUS_SHIFT_MASK))?G_MAXUINT:key;
        return FALSE;
    }
    self->shift=0;
    if(state&IBUS_RELEASE_MASK)return FALSE;
    if (state & (IBUS_CONTROL_MASK|IBUS_MOD4_MASK|IBUS_SUPER_MASK|IBUS_META_MASK|IBUS_HYPER_MASK)) { send_key(e,266); return FALSE; }
    if (state & IBUS_MOD1_MASK) return key>='1' && key<='5' ? send_key(e,261+key-'1') : FALSE;
    if (key==IBUS_KEY_F13) return send_key(e,260);
    switch(key) {
    case IBUS_KEY_Tab: return (state & IBUS_SHIFT_MASK) ? FALSE : send_key(e,9);
    case IBUS_KEY_space: return send_key(e,32);
    case IBUS_KEY_Return: case IBUS_KEY_KP_Enter: return send_key(e,13);
    case IBUS_KEY_Escape: return send_key(e,27);
    case IBUS_KEY_BackSpace: return send_key(e,8);
    case IBUS_KEY_Left: return send_key(e,256);
    case IBUS_KEY_Right: return send_key(e,257);
    case IBUS_KEY_Up: return send_key(e,258);
    case IBUS_KEY_Down: return send_key(e,259);
    default: {
        if(key>=33 && key<=126) return send_key(e,key);
        gunichar u=ibus_keyval_to_unicode(key);
        if(u>127 && g_unichar_ispunct(u)) return send_key(e,0x10000+u);
        if(key!=IBUS_KEY_Shift_L && key!=IBUS_KEY_Shift_R) send_key(e,266);
        return FALSE;
    }
    }
}
static void clicked(IBusEngine *e,guint index,guint button,guint state){
    Keyboard *self=(Keyboard *)e; self->shift=0;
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
