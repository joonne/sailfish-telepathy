import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0
import Nemo.DBus 2.0
import "TelegramAccount.js" as TelegramAccount

// Opened by Settings for an account marked as needing sign-in (Telegram ended
// its session): signs the same number in again, then has Mission Control
// reconnect it, which it does not do by itself after a failed sign-in.
// Settings clears the account's mark on credentialsUpdated.
AccountCredentialsAgent {
    id: root

    canCancelUpdate: true

    property string _number

    function _finish() {
        root.credentialsUpdated(root.accountId)
        root.goToEndDestination()
    }

    initialPage: Dialog {
        canAccept: root._number.length > 0
        acceptDestination: signIn.busyPage
        onAccepted: signIn.start(root._number)

        Column {
            width: parent.width

            DialogHeader {
                acceptText: qsTr("Sign in")
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("Telegram ended the session of %1. Sign in again to receive messages. "
                           + "Telegram will send a login code to your Telegram app or by SMS.")
                      .arg(root._number)
            }
        }
    }

    TelegramSignIn {
        id: signIn

        onSignedIn: {
            progress = qsTr("Reconnecting")
            mcAccount.typedCall("Reconnect", [], root._finish, root._finish)
        }
        onFailed: root.credentialsUpdateError(message)
    }

    DBusInterface {
        id: mcAccount
        service: "org.freedesktop.Telepathy.AccountManager"
        path: TelegramAccount.path(root.accountId)
        iface: "org.freedesktop.Telepathy.Account"
    }

    Account {
        identifier: root.accountId

        onStatusChanged: {
            if (status === Account.Initialized)
                root._number = configurationValue(root.accountProvider.serviceNames[0],
                                                  "telepathy/param-account")
        }
    }
}
