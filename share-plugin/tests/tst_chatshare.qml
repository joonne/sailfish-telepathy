import QtQuick 2.0
import QtTest 1.0
import "../qml/ChatShare.js" as Share

TestCase {
    name: "ChatShare"

    readonly property string ours: "/org/freedesktop/Telepathy/Account/signal/signal/signal_21"

    readonly property string telegram: "/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_20"

    property int nextId: 1

    function conversation(localUid, remoteUid, chatName, endTime) {
        return { "id": nextId++, "localUid": localUid, "remoteUids": [remoteUid],
                 "chatName": chatName, "endTime": new Date(endTime) }
    }

    function test_the_account_path_follows_its_service_and_id() {
        compare(Share.accountPath("signal", 21), ours)
        compare(Share.accountPath("telegram", 20), telegram)
    }

    function test_the_method_tells_the_service() {
        compare(Share.serviceOf("SignalShare"), "signal")
        compare(Share.serviceOf("TelegramShare"), "telegram")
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
        compare(chats[0].group, contactGroups[1].groups[0].id)
        compare(chats[1].chat, "ada-aci")
        compare(chats[1].label, "Ada")
    }

    // A peer without a contact or a profile name is known by their ID only.
    function test_an_unnamed_chat_is_labelled_by_its_id() {
        var contactGroups = [{ "displayNames": [""], "groups": [conversation(ours, "ada-aci", "", 1000)] }]

        compare(Share.chats(contactGroups, ours)[0].label, "ada-aci")
    }

    // telepathy-signal serves each account at its number, and stores the
    // message in the history itself.
    function test_signal_shares_go_to_telepathy_signal() {
        var call = Share.shareCall("signal", "+358401234567", "ada-aci", { "resources": [] }, "Hi", 7)

        compare(call.service, "org.freedesktop.Telepathy.ConnectionManager.signal")
        compare(call.path, "/io/github/sailfish_telepathy/Signal/358401234567")
        compare(call.iface, "io.github.sailfish_telepathy.Signal.Share")
        compare(call.method, "ShareFiles")
        compare(call.args, ["ada-aci", { "resources": [] }, "Hi"])
    }

    // Haze serves all its accounts; the page has put the message in the
    // history, and Haze names that event when it announces the message.
    function test_telegram_shares_go_to_haze_with_the_history_event() {
        var call = Share.shareCall("telegram", "+358401234567", "user123", { "resources": [] }, "Hi", 7)

        compare(call.service, "io.github.sailfish_telepathy.Haze")
        compare(call.path, "/io/github/sailfish_telepathy/Haze")
        compare(call.iface, "io.github.sailfish_telepathy.Haze.Share")
        compare(call.method, "ShareFiles")
        compare(call.args, ["+358401234567", "user123", { "resources": [] }, "Hi", 7])
    }

    function test_only_telegram_needs_the_page_to_write_the_history() {
        verify(!Share.writesHistory("signal"))
        verify(Share.writesHistory("telegram"))
    }

    // As telepathy-signal and Haze tell the share: the caption, then a line
    // for each file.
    function test_the_history_tells_the_caption_and_each_file() {
        var configuration = { "resources": [
            { "fileDescriptor": 3, "name": "view.jpg", "type": "image/jpeg" },
            { "fileDescriptor": 4, "name": "clip.mp4", "type": "video/mp4" },
            { "fileDescriptor": 5, "name": "song.ogg", "type": "audio/ogg" },
            { "fileDescriptor": 6, "name": "notes.pdf", "type": "application/pdf" }] }

        compare(Share.sharedText("Katso", configuration),
                "Katso\n[image] view.jpg\n[video] clip.mp4\n[audio] song.ogg\n[file] notes.pdf")
        compare(Share.sharedText("", configuration).split("\n")[0], "[image] view.jpg")
    }
}
