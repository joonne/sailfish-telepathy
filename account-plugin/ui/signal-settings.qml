import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0

AccountSettingsAgent {
    id: root

    function _save(blocking) {
        account.enabled = mainSettings.accountEnabled
        account.displayName = mainSettings.accountDisplayName
        // The display name is our Signal profile name; telepathy-signal
        // ignores it while it is the account's number.
        account.setConfigurationValue(root.accountProvider.serviceNames[0],
                                      "telepathy/param-profile-name",
                                      mainSettings.accountDisplayName)
        if (blocking)
            account.blockingSync()
        else
            account.sync()
    }

    initialPage: Page {
        onPageContainerChanged: {
            if (pageContainer === null) {
                root.delayDeletion = true
                root._save(false)
            }
        }

        Component.onDestruction: {
            // Settings closed while this page is open: save before the process exits.
            if (status === PageStatus.Active)
                root._save(true)
        }

        SilicaFlickable {
            anchors.fill: parent
            contentHeight: header.height + mainSettings.height + Theme.paddingLarge

            StandardAccountSettingsPullDownMenu {
                allowSync: false
                allowCredentialsUpdate: false
                onAccountDeletionRequested: {
                    root.accountDeletionRequested()
                    pageStack.pop()
                }
            }

            PageHeader {
                id: header
                title: root.accountsHeaderText
            }

            AccountMainSettingsDisplay {
                id: mainSettings
                anchors.top: header.bottom
                accountProvider: root.accountProvider
                accountDisplayName: account.displayName

                // Going offline should not wait for the page to close.
                onAccountEnabledChanged: {
                    if (account.status !== Account.Initialized && account.status !== Account.Synced)
                        return
                    if (account.enabled === accountEnabled)
                        return
                    account.enabled = accountEnabled
                    account.sync()
                }
            }

            VerticalScrollDecorator {}
        }
    }

    Account {
        id: account
        identifier: root.accountId

        onStatusChanged: {
            if (status === Account.Initialized) {
                mainSettings.accountEnabled = account.enabled
                mainSettings.accountUserName = account.configurationValue(
                            root.accountProvider.serviceNames[0], "telepathy/param-account")
            } else if (status === Account.Synced || status === Account.Error) {
                root.delayDeletion = false
            }
        }
    }
}
