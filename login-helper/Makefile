CFLAGS ?= -O2 -g
CFLAGS += -std=c11 -Wall -Wextra -Werror
GLIB_CFLAGS := $(shell pkg-config --cflags glib-2.0)
GLIB_LIBS := $(shell pkg-config --libs glib-2.0)
PREFIX ?= /usr
LIBEXECDIR ?= $(PREFIX)/libexec
DBUS_SERVICES_DIR ?= $(PREFIX)/share/dbus-1/services

CORE := src/login.c
SERVICE := io.github.sailfish_telepathy.TelegramLogin.service

telegram-tdlib-login: src/main.c $(CORE) src/login.h
	$(CC) $(CFLAGS) $(LDFLAGS) $(shell pkg-config --cflags gio-2.0 purple) -Isrc -o $@ src/main.c $(CORE) \
		$(shell pkg-config --libs gio-2.0 purple)

tests/test-login: tests/test-login.c $(CORE) src/login.h
	$(CC) $(CFLAGS) $(GLIB_CFLAGS) -Isrc -o $@ tests/test-login.c $(CORE) $(GLIB_LIBS)

check: tests/test-login
	./tests/test-login

lint:
	clang-tidy --quiet $(CORE) tests/test-login.c -- -std=c11 -Isrc $(subst -I,-isystem ,$(GLIB_CFLAGS))

install: telegram-tdlib-login
	install -D -m 755 telegram-tdlib-login $(DESTDIR)$(LIBEXECDIR)/telegram-tdlib-login
	install -D -m 644 data/$(SERVICE) $(DESTDIR)$(DBUS_SERVICES_DIR)/$(SERVICE)

clean:
	rm -f telegram-tdlib-login tests/test-login

.PHONY: check lint install clean
