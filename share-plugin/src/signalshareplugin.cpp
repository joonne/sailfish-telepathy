// The share menu's "Signal" methods: one for each enabled Signal account.

#include <QObject>

#include <Accounts/Account>
#include <Accounts/Manager>

#include <sharingplugininfov2.h>
#include <sharingplugininterfacev2.h>

#include "methods.h"

namespace {

QList<AccountSummary> accountsInSettings()
{
    Accounts::Manager manager;
    QList<AccountSummary> accounts;
    for (const Accounts::AccountId id : manager.accountList()) {
        Accounts::Account *account = manager.account(id);
        if (!account)
            continue;
        AccountSummary summary;
        summary.id = id;
        summary.provider = account->providerName();
        summary.enabled = account->isEnabled();
        summary.displayName = account->displayName();
        accounts << summary;
    }
    return accounts;
}

class SignalShareInfo : public SharingPluginInfoV2
{
public:
    QList<SharingMethodInfo> info() const override { return m_methods; }

    void query(const SharingContentHints &) override
    {
        m_methods = methodsFor(accountsInSettings());
        Q_EMIT infoReady();
    }

    void cancelQuery() override {}

private:
    QList<SharingMethodInfo> m_methods;
};

} // namespace

class SignalSharePlugin : public QObject, public SharingPluginInterfaceV2
{
    Q_OBJECT
    Q_PLUGIN_METADATA(IID "org.sailfishos.SharingPluginInterfaceV2/1.0")
    Q_INTERFACES(SharingPluginInterfaceV2)

public:
    SharingPluginInfoV2 *infoObject() override { return new SignalShareInfo; }
    QString pluginId() const override { return QStringLiteral("SignalShare"); }
};

#include "signalshareplugin.moc"
