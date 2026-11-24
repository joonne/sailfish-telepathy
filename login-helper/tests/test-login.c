#include <glib.h>

#include "login.h"

static void
test_prompt_from_title_login_code (void)
{
  g_assert_cmpint (login_prompt_from_title ("Login code"), ==, LOGIN_PROMPT_CODE);
}

static void
test_prompt_from_title_password (void)
{
  g_assert_cmpint (login_prompt_from_title ("Password"), ==, LOGIN_PROMPT_PASSWORD);
}

static void
test_prompt_from_title_unknown (void)
{
  g_assert_cmpint (login_prompt_from_title ("Two-factor authentication"), ==, LOGIN_PROMPT_UNKNOWN);
}

static void
test_prompt_from_title_email (void)
{
  g_assert_cmpint (login_prompt_from_title ("Authentication email"), ==, LOGIN_PROMPT_EMAIL);
  g_assert_cmpint (login_prompt_from_title ("Code from authentication email"), ==, LOGIN_PROMPT_EMAIL_CODE);
}

static void
test_phone_parse_strips_separators (void)
{
  g_autofree char *phone = login_phone_parse ("+358 40-123 (4567)");
  g_assert_cmpstr (phone, ==, "+358401234567");
}

static void
test_phone_parse_rejects_non_e164 (void)
{
  const char *invalid[] = { "", "358401234567", "+358 40 abc", "+123456", "+1234567890123456", "++358401234567" };
  for (size_t i = 0; i < G_N_ELEMENTS (invalid); i++) {
    g_autofree char *phone = login_phone_parse (invalid[i]);
    g_assert_null (phone);
  }
}

static void
test_step_start_connects (void)
{
  const LoginEvent start = { LOGIN_EVENT_START, LOGIN_PROMPT_UNKNOWN };
  g_assert_cmpint (login_step (LOGIN_STATE_IDLE, start), ==, LOGIN_STATE_CONNECTING);
}

static LoginEvent
prompt_event (LoginPrompt prompt)
{
  const LoginEvent event = { LOGIN_EVENT_PROMPT, prompt };
  return event;
}

static void
test_step_prompt_waits_for_input (void)
{
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, prompt_event (LOGIN_PROMPT_CODE)), ==, LOGIN_STATE_CODE);
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, prompt_event (LOGIN_PROMPT_PASSWORD)), ==, LOGIN_STATE_PASSWORD);
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, prompt_event (LOGIN_PROMPT_EMAIL)), ==, LOGIN_STATE_EMAIL);
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, prompt_event (LOGIN_PROMPT_EMAIL_CODE)), ==, LOGIN_STATE_EMAIL_CODE);
}

static void
test_step_unknown_prompt_fails (void)
{
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, prompt_event (LOGIN_PROMPT_UNKNOWN)), ==, LOGIN_STATE_FAILED);
}

static LoginEvent
event (LoginEventKind kind)
{
  const LoginEvent result = { kind, LOGIN_PROMPT_UNKNOWN };
  return result;
}

static void
test_step_submit_reconnects (void)
{
  const LoginState waiting[] = { LOGIN_STATE_CODE, LOGIN_STATE_PASSWORD, LOGIN_STATE_EMAIL, LOGIN_STATE_EMAIL_CODE };
  for (size_t i = 0; i < G_N_ELEMENTS (waiting); i++) {
    g_assert_cmpint (login_step (waiting[i], event (LOGIN_EVENT_SUBMIT)), ==, LOGIN_STATE_CONNECTING);
  }
}

static void
test_step_connected_is_done (void)
{
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, event (LOGIN_EVENT_CONNECTED)), ==, LOGIN_STATE_DONE);
}

static void
test_step_error_or_cancel_fails (void)
{
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, event (LOGIN_EVENT_ERROR)), ==, LOGIN_STATE_FAILED);
  g_assert_cmpint (login_step (LOGIN_STATE_CODE, event (LOGIN_EVENT_CANCEL)), ==, LOGIN_STATE_FAILED);
}

static void
test_step_finished_ignores_events (void)
{
  const LoginState finished[] = { LOGIN_STATE_DONE, LOGIN_STATE_FAILED };
  const LoginEvent events[] = {
    event (LOGIN_EVENT_START), prompt_event (LOGIN_PROMPT_CODE), event (LOGIN_EVENT_SUBMIT),
    event (LOGIN_EVENT_CONNECTED), event (LOGIN_EVENT_ERROR), event (LOGIN_EVENT_CANCEL),
  };
  for (size_t s = 0; s < G_N_ELEMENTS (finished); s++) {
    for (size_t e = 0; e < G_N_ELEMENTS (events); e++) {
      g_assert_cmpint (login_step (finished[s], events[e]), ==, finished[s]);
    }
  }
}

static void
test_step_ignores_out_of_order_events (void)
{
  g_assert_cmpint (login_step (LOGIN_STATE_CODE, event (LOGIN_EVENT_START)), ==, LOGIN_STATE_CODE);
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, event (LOGIN_EVENT_START)), ==, LOGIN_STATE_CONNECTING);
  g_assert_cmpint (login_step (LOGIN_STATE_CONNECTING, event (LOGIN_EVENT_SUBMIT)), ==, LOGIN_STATE_CONNECTING);
  g_assert_cmpint (login_step (LOGIN_STATE_IDLE, event (LOGIN_EVENT_SUBMIT)), ==, LOGIN_STATE_IDLE);
  g_assert_cmpint (login_step (LOGIN_STATE_IDLE, prompt_event (LOGIN_PROMPT_CODE)), ==, LOGIN_STATE_IDLE);
  g_assert_cmpint (login_step (LOGIN_STATE_IDLE, event (LOGIN_EVENT_CONNECTED)), ==, LOGIN_STATE_IDLE);
}

static void
test_state_names (void)
{
  const struct {
    LoginState state;
    const char *name;
  } names[] = {
    { LOGIN_STATE_IDLE, "idle" },         { LOGIN_STATE_CONNECTING, "connecting" },
    { LOGIN_STATE_CODE, "code" },         { LOGIN_STATE_PASSWORD, "password" },
    { LOGIN_STATE_EMAIL, "email" },       { LOGIN_STATE_EMAIL_CODE, "email-code" },
    { LOGIN_STATE_DONE, "done" },         { LOGIN_STATE_FAILED, "failed" },
  };
  for (size_t i = 0; i < G_N_ELEMENTS (names); i++) {
    g_assert_cmpstr (login_state_name (names[i].state), ==, names[i].name);
  }
}

int
main (int argc, char **argv)
{
  g_test_init (&argc, &argv, NULL);
  g_test_add_func ("/prompt/from-title/login-code", test_prompt_from_title_login_code);
  g_test_add_func ("/prompt/from-title/password", test_prompt_from_title_password);
  g_test_add_func ("/prompt/from-title/unknown", test_prompt_from_title_unknown);
  g_test_add_func ("/prompt/from-title/email", test_prompt_from_title_email);
  g_test_add_func ("/phone/parse/strips-separators", test_phone_parse_strips_separators);
  g_test_add_func ("/phone/parse/rejects-non-e164", test_phone_parse_rejects_non_e164);
  g_test_add_func ("/step/start-connects", test_step_start_connects);
  g_test_add_func ("/step/prompt-waits-for-input", test_step_prompt_waits_for_input);
  g_test_add_func ("/step/unknown-prompt-fails", test_step_unknown_prompt_fails);
  g_test_add_func ("/step/submit-reconnects", test_step_submit_reconnects);
  g_test_add_func ("/step/connected-is-done", test_step_connected_is_done);
  g_test_add_func ("/step/error-or-cancel-fails", test_step_error_or_cancel_fails);
  g_test_add_func ("/step/finished-ignores-events", test_step_finished_ignores_events);
  g_test_add_func ("/step/ignores-out-of-order-events", test_step_ignores_out_of_order_events);
  g_test_add_func ("/state/names", test_state_names);
  return g_test_run ();
}
