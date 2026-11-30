#include "methods.h"

QList<SharingMethodInfo> methodsFor(const QList<AccountSummary> &accounts)
{
    QList<SharingMethodInfo> methods;
    for (const AccountSummary &account : accounts) {
        if (account.provider != QLatin1String("signal") || !account.enabled)
            continue;
        SharingMethodInfo method;
        method.setDisplayName(QStringLiteral("Signal"));
        method.setSubtitle(account.displayName);
        method.setMethodId(QStringLiteral("SignalShare"));
        method.setMethodIcon(QStringLiteral("image://theme/icon-m-chat"));
        method.setAccountId(account.id);
        method.setShareUIPath(
            QStringLiteral("/usr/share/nemo-transferengine/plugins/sharing/SignalShare.qml"));
        method.setCapabilities({QStringLiteral("*")});
        method.setSupportsMultipleFiles(true);
        methods << method;
    }
    return methods;
}
