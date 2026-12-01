#pragma once

#include <QList>
#include <QString>

#include <sharingmethodinfo.h>

// An account in Settings, as far as sharing needs it.
struct AccountSummary
{
    quint32 id = 0;
    QString provider;
    bool enabled = false;
    QString displayName;
};

// A share method for each enabled Signal or Telegram account, for any files.
QList<SharingMethodInfo> methodsFor(const QList<AccountSummary> &accounts);
