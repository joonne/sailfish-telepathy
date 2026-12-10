import QtQuick 2.0
import Sailfish.Silica 1.0
import "TelegramSignIn.js" as SignIn

// Signs in to Telegram through the login helper: shows its prompts as dialogs
// and its progress on busyPage, which the caller's first dialog accepts to.
Item {
    id: root

    property string progress
    property string error
    readonly property alias account: login.account
    readonly property Component busyPage: busyComponent

    property var _pendingPrompt: null

    signal signedIn
    signal failed(string message)

    function start(phone) {
        progress = qsTr("Connecting to Telegram")
        error = ""
        login.start(phone)
    }

    function fail(message) {
        error = message.length > 0 ? message : qsTr("Sign-in failed")
        root.failed(error)
    }

    // The page stack ignores pushes while animating, and the next prompt often
    // arrives while the previous dialog is still closing.
    function _showPendingPrompt() {
        if (_pendingPrompt === null || pageStack.busy)
            return
        var properties = _pendingPrompt
        _pendingPrompt = null
        pageStack.animatorPush(inputDialogComponent, properties)
    }

    Component {
        id: busyComponent

        TelegramBusyPage {
            progress: root.progress
            error: root.error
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
                root.signedIn()
            } else if (loginState === "failed") {
                root.fail(detail)
            } else if (loginState === "connecting") {
                root.progress = qsTr("Connecting to Telegram")
            } else {
                var prompt = SignIn.prompt(loginState, detail)
                if (prompt !== null) {
                    root._pendingPrompt = prompt
                    root._showPendingPrompt()
                }
            }
        }
        onCallFailed: root.fail(message)
    }

    Connections {
        target: pageStack
        onBusyChanged: root._showPendingPrompt()
    }
}
