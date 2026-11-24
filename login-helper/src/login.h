#pragma once

typedef enum {
  LOGIN_PROMPT_UNKNOWN,
  LOGIN_PROMPT_CODE,
  LOGIN_PROMPT_PASSWORD,
  LOGIN_PROMPT_EMAIL,
  LOGIN_PROMPT_EMAIL_CODE,
} LoginPrompt;

LoginPrompt login_prompt_from_title (const char *title);

/* Returns a newly allocated E.164 number, or NULL if text is not one. */
char *login_phone_parse (const char *text);

typedef enum {
  LOGIN_STATE_IDLE,
  LOGIN_STATE_CONNECTING,
  LOGIN_STATE_CODE,
  LOGIN_STATE_PASSWORD,
  LOGIN_STATE_EMAIL,
  LOGIN_STATE_EMAIL_CODE,
  LOGIN_STATE_DONE,
  LOGIN_STATE_FAILED,
} LoginState;

typedef enum {
  LOGIN_EVENT_START,
  LOGIN_EVENT_PROMPT,
  LOGIN_EVENT_SUBMIT,
  LOGIN_EVENT_CONNECTED,
  LOGIN_EVENT_ERROR,
  LOGIN_EVENT_CANCEL,
} LoginEventKind;

typedef struct {
  LoginEventKind kind;
  LoginPrompt prompt; /* For LOGIN_EVENT_PROMPT only. */
} LoginEvent;

LoginState login_step (LoginState state, LoginEvent event);

/* Stable name of a state, as sent over D-Bus. */
const char *login_state_name (LoginState state);
