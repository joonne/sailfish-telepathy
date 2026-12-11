import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0

// Signs in to Telegram first, then creates the account, so a failed sign-in
// leaves nothing behind and Haze finds a finished session when it connects.
AccountCreationAgent {
    id: root

    property bool _configured

    initialPage: Dialog {
        id: phoneDialog

        canAccept: phoneField.acceptableInput
        acceptDestination: signIn.busyPage
        onAccepted: signIn.start(phoneField.text)

        Column {
            width: parent.width
            spacing: Theme.paddingMedium

            DialogHeader {
                acceptText: qsTr("Sign in")
            }

            // Telegram's API terms (§2.2) ask apps to say they use its API.
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: qsTr("Sailfish Telepathy brings your Telegram chats to Messages through the Telegram API. "
                           + "It is not an official Telegram app.")
            }

            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("Telegram will send a login code to your Telegram app or by SMS.")
            }

            TextField {
                id: phoneField
                width: parent.width
                label: qsTr("Phone number with country code")
                placeholderText: "+358 40 123 4567"
                inputMethodHints: Qt.ImhDialableCharactersOnly
                validator: RegExpValidator { regExp: /^\+[0-9 ()-]{7,}$/ }
                EnterKey.enabled: acceptableInput
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: phoneDialog.accept()
            }
        }
    }

    TelegramSignIn {
        id: signIn

        onSignedIn: {
            progress = qsTr("Creating account")
            root.accountManager.createAccount(root.accountProvider.name)
        }
        onFailed: root.accountCreationError(message)
    }

    Connections {
        target: root.accountManager
        onAccountCreated: {
            if (providerName === root.accountProvider.name)
                newAccount.identifier = accountId
        }
        onAccountCreationFailed: signIn.fail(message)
    }

    Account {
        id: newAccount

        onStatusChanged: {
            if (status === Account.Initialized && !root._configured) {
                var service = root.accountProvider.serviceNames[0]
                root._configured = true
                displayName = signIn.account
                setConfigurationValue(service, "telepathy/param-account", signIn.account)
                enableWithService(service)
                enabled = true
                sync()
            } else if (status === Account.Synced && root._configured) {
                root.accountCreated(identifier)
                root.goToEndDestination()
            } else if (status === Account.Error) {
                signIn.fail(errorMessage)
            }
        }
    }
}
