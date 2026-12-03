import QtQuick 2.0
import QtTest 1.0
import "../ui/TelegramGroups.js" as Groups

TestCase {
    name: "TelegramGroups"

    // Haze lists each group as [room, title]; Messages opens a room from the
    // account's Telepathy path and the room.
    function test_conversation_names_the_account_and_the_room() {
        compare(Groups.conversation(7, ["chat5", "Choir"]),
                ["/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/telegram_7", "chat5"])
    }

    function test_a_group_without_a_title_gets_the_fallback() {
        compare(Groups.displayTitle(["chat5", "Choir"], "Unnamed group"), "Choir")
        compare(Groups.displayTitle(["chat6", ""], "Unnamed group"), "Unnamed group")
    }
}
