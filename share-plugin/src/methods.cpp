#include "methods.h"

namespace {

// The services the page shares to, by their accounts' provider.
struct Service
{
    QLatin1String provider;
    QLatin1String displayName;
    QLatin1String methodId;
};

const Service Services[] = {
    {QLatin1String("signal"), QLatin1String("Signal"), QLatin1String("SignalShare")},
    {QLatin1String("telegram"), QLatin1String("Telegram"), QLatin1String("TelegramShare")},
};

const Service *serviceFor(const QString &provider)
{
    for (const Service &service : Services) {
        if (provider == service.provider)
            return &service;
    }
    return nullptr;
}

} // namespace

QList<SharingMethodInfo> methodsFor(const QList<AccountSummary> &accounts)
{
    QList<SharingMethodInfo> methods;
    for (const AccountSummary &account : accounts) {
        const Service *service = serviceFor(account.provider);
        if (!service || !account.enabled)
            continue;
        SharingMethodInfo method;
        method.setDisplayName(service->displayName);
        method.setSubtitle(account.displayName);
        method.setMethodId(service->methodId);
        method.setMethodIcon(QStringLiteral("image://theme/icon-m-chat"));
        method.setAccountId(account.id);
        method.setShareUIPath(
            QStringLiteral("/usr/share/nemo-transferengine/plugins/sharing/ChatShare.qml"));
        method.setCapabilities({QStringLiteral("*")});
        method.setSupportsMultipleFiles(true);
        methods << method;
    }
    return methods;
}
