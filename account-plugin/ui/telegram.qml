import QtQuick 2.0
import Sailfish.Silica 1.0
import Sailfish.Accounts 1.0
import com.jolla.settings.accounts 1.0

// Signs in to Telegram first, then creates the account, so a failed sign-in
// leaves nothing behind and Haze finds a finished session when it connects.
AccountCreationAgent {
    id: root

    property bool _configured
    property var _pendingPrompt: null
    property string _progress
    property string _error

    function _fail(message) {
        _error = message.length > 0 ? message : qsTr("Sign-in failed")
        root.accountCreationError(_error)
    }

    function _prompt(state, detail) {
        var prompts = {
            "code": { title: qsTr("Login code"), label: qsTr("Code"), masked: false,
                      hints: Qt.ImhDigitsOnly },
            "password": { title: qsTr("Two-step verification"), label: qsTr("Telegram password"), masked: true,
                          hints: Qt.ImhNone,
                          intro: qsTr("Telegram accepted your login code. Enter the two-step verification "
                                      + "password you set in Telegram, not a code.") },
            "email": { title: qsTr("Login e-mail"), label: qsTr("E-mail address"), masked: false,
                       hints: Qt.ImhEmailCharactersOnly },
            "email-code": { title: qsTr("E-mail code"), label: qsTr("Code"), masked: false,
                            hints: Qt.ImhDigitsOnly }
        }
        var prompt = prompts[state]
        if (prompt === undefined)
            return
        root._pendingPrompt = {
            "title": prompt.title, "label": prompt.label,
            "detail": prompt.intro !== undefined ? prompt.intro + "\n\n" + detail : detail,
            "masked": prompt.masked, "inputMethodHints": prompt.hints
        }
        _showPendingPrompt()
    }

    // The page stack ignores pushes while animating, and the next prompt often
    // arrives while the previous dialog is still closing.
    function _showPendingPrompt() {
        if (root._pendingPrompt === null || pageStack.busy)
            return
        var properties = root._pendingPrompt
        root._pendingPrompt = null
        pageStack.animatorPush(inputDialogComponent, properties)
    }

    initialPage: Dialog {
        id: phoneDialog

        canAccept: phoneField.acceptableInput
        acceptDestination: busyComponent
        onAccepted: {
            root._progress = qsTr("Connecting to Telegram")
            root._error = ""
            login.start(phoneField.text)
        }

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

    Component {
        id: busyComponent

        TelegramBusyPage {
            progress: root._progress
            error: root._error
            onCancelRequested: login.cancel()
        }
    }

    Component {
        id: inputDialogComponent

        TelegramInputDialog {
            onAccepted: login.submit(value)
            onRejected: login.cancel()
        }
    }

    TelegramLogin {
        id: login

        onLoginStateChanged: {
            if (loginState === "done") {
                root._progress = qsTr("Creating account")
                root.accountManager.createAccount(root.accountProvider.name)
            } else if (loginState === "failed") {
                root._fail(detail)
            } else if (loginState === "connecting") {
                root._progress = qsTr("Connecting to Telegram")
            } else {
                root._prompt(loginState, detail)
            }
        }
        onCallFailed: root._fail(message)
    }

    Connections {
        target: pageStack
        onBusyChanged: root._showPendingPrompt()
    }

    Connections {
        target: root.accountManager
        onAccountCreated: {
            if (providerName === root.accountProvider.name)
                newAccount.identifier = accountId
        }
        onAccountCreationFailed: root._fail(message)
    }

    Account {
        id: newAccount

        onStatusChanged: {
            if (status === Account.Initialized && !root._configured) {
                var service = root.accountProvider.serviceNames[0]
                root._configured = true
                displayName = login.account
                setConfigurationValue(service, "telepathy/param-account", login.account)
                enableWithService(service)
                enabled = true
                sync()
            } else if (status === Account.Synced && root._configured) {
                root.accountCreated(identifier)
                root.goToEndDestination()
            } else if (status === Account.Error) {
                root._fail(errorMessage)
            }
        }
    }
}
