import QtQuick 2.0
import QtTest 1.0
import "../qml/SignalShare.js" as Share

TestCase {
    name: "SignalShare"

    readonly property string ours: "/org/freedesktop/Telepathy/Account/signal/signal/signal_21"

    function conversation(localUid, remoteUid, chatName, endTime) {
        return { "localUid": localUid, "remoteUids": [remoteUid], "chatName": chatName,
                 "endTime": new Date(endTime) }
    }

    function test_the_account_path_follows_its_id() {
        compare(Share.accountPath(21), ours)
    }

    function test_the_share_object_follows_the_number() {
        compare(Share.sharePath("+358401234567"), "/io/github/sailfish_telepathy/Signal/358401234567")
    }

    function test_chats_are_the_accounts_newest_first() {
        var contactGroups = [
            { "displayNames": ["Ada"], "groups": [conversation(ours, "ada-aci", "", 1000),
                                                  conversation("/ring/tel/ril_0", "+3584", "", 9000)] },
            { "displayNames": [], "groups": [conversation(ours, "group-id", "Book club", 3000)] },
            { "displayNames": ["Telegram friend"],
              "groups": [conversation("/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_20",
                                      "123", "", 5000)] }
        ]

        var chats = Share.chats(contactGroups, ours)

        compare(chats.length, 2)
        compare(chats[0].chat, "group-id")
        compare(chats[0].label, "Book club")
        compare(chats[1].chat, "ada-aci")
        compare(chats[1].label, "Ada")
    }

    // A peer without a contact or a profile name is known by their ID only.
    function test_an_unnamed_chat_is_labelled_by_its_id() {
        var contactGroups = [{ "displayNames": [""], "groups": [conversation(ours, "ada-aci", "", 1000)] }]

        compare(Share.chats(contactGroups, ours)[0].label, "ada-aci")
    }
}
