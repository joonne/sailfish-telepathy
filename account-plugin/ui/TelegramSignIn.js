.pragma library

// The dialog for a login helper state that asks for input, or null.
function prompt(state, detail) {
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
    var p = prompts[state]
    if (p === undefined)
        return null
    return {
        "title": p.title, "label": p.label,
        "detail": p.intro !== undefined ? p.intro + "\n\n" + detail : detail,
        "masked": p.masked, "inputMethodHints": p.hints
    }
}
