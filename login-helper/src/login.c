#include "login.h"

#include <glib.h>
#include <string.h>

/* Dialog titles used by tdlib-purple's purple_request_input calls, untranslated. */
static const struct {
  const char *title;
  LoginPrompt prompt;
} prompt_titles[] = {
  { "Login code", LOGIN_PROMPT_CODE },
  { "Password", LOGIN_PROMPT_PASSWORD },
  { "Authentication email", LOGIN_PROMPT_EMAIL },
  { "Code from authentication email", LOGIN_PROMPT_EMAIL_CODE },
};

LoginPrompt
login_prompt_from_title (const char *title)
{
  for (size_t i = 0; i < G_N_ELEMENTS (prompt_titles); i++) {
    if (strcmp (title, prompt_titles[i].title) == 0) {
      return prompt_titles[i].prompt;
    }
  }
  return LOGIN_PROMPT_UNKNOWN;
}

/* E.164: a leading '+' and at most 15 digits; 7 is the shortest in use. */
static gboolean
is_e164 (const char *phone)
{
  if (phone[0] != '+') {
    return FALSE;
  }
  const size_t digits = strlen (phone + 1);
  return digits >= 7 && digits <= 15 && strspn (phone + 1, "0123456789") == digits;
}

char *
login_phone_parse (const char *text)
{
  GString *phone = g_string_new (NULL);
  for (const char *c = text; *c != '\0'; c++) {
    if (strchr (" -()", *c) == NULL) {
      g_string_append_c (phone, *c);
    }
  }
  if (!is_e164 (phone->str)) {
    g_string_free (phone, TRUE);
    return NULL;
  }
  return g_string_free (phone, FALSE);
}

static LoginState
waiting_state (LoginPrompt prompt)
{
  switch (prompt) {
  case LOGIN_PROMPT_CODE:
    return LOGIN_STATE_CODE;
  case LOGIN_PROMPT_PASSWORD:
    return LOGIN_STATE_PASSWORD;
  case LOGIN_PROMPT_EMAIL:
    return LOGIN_STATE_EMAIL;
  case LOGIN_PROMPT_EMAIL_CODE:
    return LOGIN_STATE_EMAIL_CODE;
  case LOGIN_PROMPT_UNKNOWN:
    break;
  }
  return LOGIN_STATE_FAILED;
}

static gboolean
awaits_input (LoginState state)
{
  return state == LOGIN_STATE_CODE || state == LOGIN_STATE_PASSWORD || state == LOGIN_STATE_EMAIL
         || state == LOGIN_STATE_EMAIL_CODE;
}

LoginState
login_step (LoginState state, LoginEvent event)
{
  if (state == LOGIN_STATE_DONE || state == LOGIN_STATE_FAILED) {
    return state;
  }
  if (state == LOGIN_STATE_IDLE) {
    return event.kind == LOGIN_EVENT_START ? LOGIN_STATE_CONNECTING : state;
  }
  switch (event.kind) {
  case LOGIN_EVENT_START:
    return state;
  case LOGIN_EVENT_PROMPT:
    return waiting_state (event.prompt);
  case LOGIN_EVENT_SUBMIT:
    return awaits_input (state) ? LOGIN_STATE_CONNECTING : state;
  case LOGIN_EVENT_CONNECTED:
    return LOGIN_STATE_DONE;
  case LOGIN_EVENT_ERROR:
  case LOGIN_EVENT_CANCEL:
    return LOGIN_STATE_FAILED;
  }
  return state;
}

const char *
login_state_name (LoginState state)
{
  switch (state) {
  case LOGIN_STATE_IDLE:
    return "idle";
  case LOGIN_STATE_CONNECTING:
    return "connecting";
  case LOGIN_STATE_CODE:
    return "code";
  case LOGIN_STATE_PASSWORD:
    return "password";
  case LOGIN_STATE_EMAIL:
    return "email";
  case LOGIN_STATE_EMAIL_CODE:
    return "email-code";
  case LOGIN_STATE_DONE:
    return "done";
  case LOGIN_STATE_FAILED:
    return "failed";
  }
  return "failed";
}
