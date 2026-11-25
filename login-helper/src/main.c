/* telegram-tdlib-login: D-Bus front for the telegram-tdlib libpurple plugin's login prompts.
 *
 * Hosts libpurple with the same plugin and session directory as telepathy-haze, so the
 * Settings account plugin can log in before Haze connects. Login logic lives in login.c;
 * this file only connects D-Bus and libpurple to it. Never log submitted values: libpurple
 * debug output stays disabled because tdlib-purple logs the codes it receives.
 */
#include "login.h"

#include <gio/gio.h>
#include <glib/gstdio.h>
#include <purple.h>

#define BUS_NAME "io.github.sailfish_telepathy.TelegramLogin"
#define OBJECT_PATH "/io/github/sailfish_telepathy/TelegramLogin"
#define INTERFACE BUS_NAME
#define UI_ID "telegram-tdlib-login"
#define PROTOCOL "telegram-tdlib"
#define FINISH_DELAY_SECONDS 2
#define IDLE_EXIT_SECONDS 60

static const char introspection_xml[]
    = "<node>"
      "  <interface name='" INTERFACE "'>"
      "    <method name='Start'>"
      "      <arg type='s' name='phone' direction='in'/><arg type='s' name='account' direction='out'/>"
      "    </method>"
      "    <method name='Submit'><arg type='s' name='value' direction='in'/></method>"
      "    <method name='Cancel'/>"
      "    <signal name='StateChanged'>"
      "      <arg type='s' name='state'/><arg type='s' name='detail'/>"
      "    </signal>"
      "    <property name='State' type='s' access='read'/>"
      "    <property name='Detail' type='s' access='read'/>"
      "  </interface>"
      "</node>";

typedef struct {
  GCallback ok_cb;
  GCallback cancel_cb;
  void *user_data;
} PendingInput;

static struct {
  GMainLoop *loop;
  GDBusConnection *bus;
  LoginState state;
  char *detail;
  PurpleAccount *account;
  PendingInput *pending;
  guint caller_watch;
  char *user_dir;
} app = { .state = LOGIN_STATE_IDLE };

static gboolean
quit (gpointer data)
{
  (void) data;
  g_main_loop_quit (app.loop);
  return G_SOURCE_REMOVE;
}

static gboolean
quit_if_idle (gpointer data)
{
  (void) data;
  if (app.state == LOGIN_STATE_IDLE) {
    g_main_loop_quit (app.loop);
  }
  return G_SOURCE_REMOVE;
}

static void
publish (void)
{
  g_dbus_connection_emit_signal (app.bus, NULL, OBJECT_PATH, INTERFACE, "StateChanged",
                                 g_variant_new ("(ss)", login_state_name (app.state), app.detail), NULL);
}

/* Closes the session before announcing the result: tdlib-purple closes TDLib synchronously,
 * so once "done" is seen the session database is free for telepathy-haze. Runs from idle
 * because the triggering libpurple callbacks run inside tdlib-purple's own client. */
static gboolean
finish (gpointer data)
{
  (void) data;
  if (app.account != NULL && !purple_account_is_disconnected (app.account)) {
    purple_account_disconnect (app.account);
  }
  publish ();
  g_timeout_add_seconds (FINISH_DELAY_SECONDS, quit, NULL);
  return G_SOURCE_REMOVE;
}

/* Applies an event and publishes any state change. */
static void
apply (LoginEvent event, const char *detail)
{
  const LoginState next = login_step (app.state, event);
  if (next == app.state) {
    return;
  }
  app.state = next;
  g_free (app.detail);
  app.detail = g_strdup (detail != NULL ? detail : "");
  if (next == LOGIN_STATE_DONE || next == LOGIN_STATE_FAILED) {
    g_idle_add (finish, NULL);
  } else {
    publish ();
  }
}

static LoginEvent
event_of (LoginEventKind kind)
{
  const LoginEvent event = { kind, LOGIN_PROMPT_UNKNOWN };
  return event;
}

/* libpurple request UI: route prompts to D-Bus */

static void *
request_input (const char *title, const char *primary, const char *secondary,
               const char *default_value, gboolean multiline, gboolean masked, gchar *hint,
               const char *ok_text, GCallback ok_cb, const char *cancel_text, GCallback cancel_cb,
               PurpleAccount *account, const char *who, PurpleConversation *conv, void *user_data)
{
  (void) default_value, (void) multiline, (void) masked, (void) hint, (void) ok_text;
  (void) cancel_text, (void) account, (void) who, (void) conv;

  g_free (app.pending);
  app.pending = g_new (PendingInput, 1);
  *app.pending = (PendingInput) { ok_cb, cancel_cb, user_data };

  g_autofree char *detail = g_strstrip (g_strjoin ("\n", primary != NULL ? primary : "",
                                                   secondary != NULL ? secondary : "", NULL));
  const LoginEvent event = { LOGIN_EVENT_PROMPT, login_prompt_from_title (title) };
  apply (event, detail);
  return app.pending;
}

static void
close_request (PurpleRequestType type, void *handle)
{
  (void) type;
  if (handle == app.pending) {
    g_clear_pointer (&app.pending, g_free);
  }
}

static PurpleRequestUiOps request_ops = {
  .request_input = request_input,
  .close_request = close_request,
};

/* libpurple connection UI: success and failure */

static void
connected (PurpleConnection *gc)
{
  (void) gc;
  apply (event_of (LOGIN_EVENT_CONNECTED), NULL);
}

static void
report_disconnect_reason (PurpleConnection *gc, PurpleConnectionError reason, const char *text)
{
  (void) gc, (void) reason;
  apply (event_of (LOGIN_EVENT_ERROR), text);
}

static PurpleConnectionUiOps connection_ops = {
  .connected = connected,
  .report_disconnect_reason = report_disconnect_reason,
};

/* libpurple event loop on GLib, as in libpurple's example/nullclient.c */

typedef struct {
  PurpleInputFunction function;
  gpointer data;
} IoClosure;

static gboolean
io_invoke (GIOChannel *source, GIOCondition condition, gpointer data)
{
  const IoClosure *closure = data;
  int purple_cond = 0;
  if ((condition & (G_IO_IN | G_IO_HUP | G_IO_ERR)) != 0) {
    purple_cond |= PURPLE_INPUT_READ;
  }
  if ((condition & (G_IO_OUT | G_IO_HUP | G_IO_ERR | G_IO_NVAL)) != 0) {
    purple_cond |= PURPLE_INPUT_WRITE;
  }
  closure->function (closure->data, g_io_channel_unix_get_fd (source), (PurpleInputCondition) purple_cond);
  return G_SOURCE_CONTINUE;
}

static guint
input_add (gint fd, PurpleInputCondition condition, PurpleInputFunction function, gpointer data)
{
  IoClosure *closure = g_new (IoClosure, 1);
  *closure = (IoClosure) { function, data };
  int cond = 0;
  if ((condition & PURPLE_INPUT_READ) != 0) {
    cond |= G_IO_IN | G_IO_HUP | G_IO_ERR;
  }
  if ((condition & PURPLE_INPUT_WRITE) != 0) {
    cond |= G_IO_OUT | G_IO_HUP | G_IO_ERR | G_IO_NVAL;
  }
  GIOChannel *channel = g_io_channel_unix_new (fd);
  const guint id = g_io_add_watch_full (channel, G_PRIORITY_DEFAULT, (GIOCondition) cond, io_invoke,
                                        closure, g_free);
  g_io_channel_unref (channel);
  return id;
}

static PurpleEventLoopUiOps eventloop_ops = {
  .timeout_add = g_timeout_add,
  .timeout_remove = g_source_remove,
  .input_add = input_add,
  .input_remove = g_source_remove,
  .timeout_add_seconds = g_timeout_add_seconds,
};

/* libpurple core UI: tdlib-purple reads the UI name from here */

static GHashTable *
get_ui_info (void)
{
  static GHashTable *info = NULL;
  if (info == NULL) {
    info = g_hash_table_new (g_str_hash, g_str_equal);
    g_hash_table_insert (info, (gpointer) "name", (gpointer) UI_ID);
  }
  return info;
}

static PurpleCoreUiOps core_ops = {
  .get_ui_info = get_ui_info,
};

/* D-Bus methods */

static void
caller_vanished (GDBusConnection *bus, const char *name, gpointer data)
{
  (void) bus, (void) name, (void) data;
  apply (event_of (LOGIN_EVENT_CANCEL), "Cancelled");
}

static void
start (GDBusMethodInvocation *invocation, const char *text)
{
  g_autofree char *phone = login_phone_parse (text);
  if (phone == NULL) {
    g_dbus_method_invocation_return_error_literal (invocation, G_DBUS_ERROR, G_DBUS_ERROR_INVALID_ARGS,
                                                   "Not an international phone number");
    return;
  }
  if (purple_find_prpl (PROTOCOL) == NULL) {
    g_dbus_method_invocation_return_error_literal (invocation, G_DBUS_ERROR, G_DBUS_ERROR_FAILED,
                                                   "The " PROTOCOL " libpurple plugin is not installed");
    return;
  }
  if (login_step (app.state, event_of (LOGIN_EVENT_START)) == app.state) {
    g_dbus_method_invocation_return_error_literal (invocation, G_DBUS_ERROR, G_DBUS_ERROR_FAILED,
                                                   "Login already started");
    return;
  }
  app.caller_watch = g_bus_watch_name_on_connection (app.bus, g_dbus_method_invocation_get_sender (invocation),
                                                     G_BUS_NAME_WATCHER_FLAGS_NONE, NULL, caller_vanished,
                                                     NULL, NULL);
  apply (event_of (LOGIN_EVENT_START), NULL);
  g_dbus_method_invocation_return_value (invocation, g_variant_new ("(s)", phone));

  app.account = purple_account_new (phone, PROTOCOL);
  purple_accounts_add (app.account);
  /* libpurple only connects accounts enabled for this UI; enabling may already connect. */
  purple_account_set_enabled (app.account, UI_ID, TRUE);
  if (purple_account_is_disconnected (app.account)) {
    purple_account_connect (app.account);
  }
}

static void
submit (GDBusMethodInvocation *invocation, const char *value)
{
  if (app.pending == NULL || login_step (app.state, event_of (LOGIN_EVENT_SUBMIT)) == app.state) {
    g_dbus_method_invocation_return_error_literal (invocation, G_DBUS_ERROR, G_DBUS_ERROR_FAILED,
                                                   "No input requested");
    return;
  }
  PendingInput *pending = g_steal_pointer (&app.pending);
  apply (event_of (LOGIN_EVENT_SUBMIT), NULL);
  g_dbus_method_invocation_return_value (invocation, NULL);
  ((PurpleRequestInputCb) pending->ok_cb) (pending->user_data, value);
  g_free (pending);
}

static void
cancel (GDBusMethodInvocation *invocation)
{
  apply (event_of (LOGIN_EVENT_CANCEL), "Cancelled");
  g_dbus_method_invocation_return_value (invocation, NULL);
}

static void
method_call (GDBusConnection *bus, const char *sender, const char *path, const char *interface,
             const char *method, GVariant *parameters, GDBusMethodInvocation *invocation, gpointer data)
{
  (void) bus, (void) sender, (void) path, (void) interface, (void) data;
  const char *text = NULL;
  if (g_strcmp0 (method, "Start") == 0) {
    g_variant_get (parameters, "(&s)", &text);
    start (invocation, text);
  } else if (g_strcmp0 (method, "Submit") == 0) {
    g_variant_get (parameters, "(&s)", &text);
    submit (invocation, text);
  } else {
    cancel (invocation);
  }
}

static GVariant *
get_property (GDBusConnection *bus, const char *sender, const char *path, const char *interface,
              const char *property, GError **error, gpointer data)
{
  (void) bus, (void) sender, (void) path, (void) interface, (void) error, (void) data;
  return g_variant_new_string (g_strcmp0 (property, "State") == 0 ? login_state_name (app.state)
                                                                   : (app.detail != NULL ? app.detail : ""));
}

static const GDBusInterfaceVTable vtable = { .method_call = method_call, .get_property = get_property };

static void
bus_acquired (GDBusConnection *bus, const char *name, gpointer data)
{
  (void) name, (void) data;
  GDBusNodeInfo *node = g_dbus_node_info_new_for_xml (introspection_xml, NULL);
  app.bus = bus;
  g_dbus_connection_register_object (bus, OBJECT_PATH, node->interfaces[0], &vtable, NULL, NULL, NULL);
  g_dbus_node_info_unref (node);
}

static void
name_lost (GDBusConnection *bus, const char *name, gpointer data)
{
  (void) bus, (void) name, (void) data;
  g_main_loop_quit (app.loop);
}

/* Removes the throwaway libpurple user directory; the TDLib session lives elsewhere. */
static void
remove_tree (const char *path)
{
  GDir *dir = g_dir_open (path, 0, NULL);
  if (dir != NULL) {
    const char *entry = NULL;
    while ((entry = g_dir_read_name (dir)) != NULL) {
      g_autofree char *child = g_build_filename (path, entry, NULL);
      remove_tree (child);
    }
    g_dir_close (dir);
  }
  g_remove (path);
}

int
main (void)
{
  app.user_dir = g_dir_make_tmp ("telegram-tdlib-login-XXXXXX", NULL);
  if (app.user_dir == NULL) {
    return 1;
  }
  purple_util_set_user_dir (app.user_dir);
  purple_debug_set_enabled (FALSE);
  purple_core_set_ui_ops (&core_ops);
  purple_eventloop_set_ui_ops (&eventloop_ops);
  if (!purple_core_init (UI_ID)) {
    remove_tree (app.user_dir);
    return 1;
  }
  purple_set_blist (purple_blist_new ());
  purple_request_set_ui_ops (&request_ops);
  purple_connections_set_ui_ops (&connection_ops);

  app.loop = g_main_loop_new (NULL, FALSE);
  const guint owner = g_bus_own_name (G_BUS_TYPE_SESSION, BUS_NAME, G_BUS_NAME_OWNER_FLAGS_NONE, bus_acquired,
                                      NULL, name_lost, NULL, NULL);
  g_timeout_add_seconds (IDLE_EXIT_SECONDS, quit_if_idle, NULL);
  g_main_loop_run (app.loop);

  g_bus_unown_name (owner);
  if (app.caller_watch != 0) {
    g_bus_unwatch_name (app.caller_watch);
  }
  purple_core_quit ();
  remove_tree (app.user_dir);
  return 0;
}
