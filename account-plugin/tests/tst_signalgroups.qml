import QtQuick 2.0
import QtTest 1.0
import "../ui/SignalGroups.js" as Groups

TestCase {
    name: "SignalGroups"

    function group(title, membership) {
        return { "id": title + "-id", "title": title, "membership": membership }
    }

    function titles(list) {
        return list.map(function (g) { return g.title })
    }

    function test_sections_put_invitations_apart_from_groups() {
        var result = Groups.sections([group("Book club", Groups.Member),
                                      group("Choir", Groups.Invited),
                                      group("Neighbours", Groups.InvitedByNumber)])

        compare(titles(result.invitations), ["Choir", "Neighbours"])
        compare(titles(result.groups), ["Book club"])
    }

    function test_sections_sort_by_title_ignoring_case() {
        var result = Groups.sections([group("choir", Groups.Member),
                                      group("Book club", Groups.Member),
                                      group("Archery", Groups.Member)])

        compare(titles(result.groups), ["Archery", "Book club", "choir"])
    }

    function test_sections_ignore_unknown_memberships() {
        var result = Groups.sections([group("Book club", 7)])

        compare(result.invitations.length, 0)
        compare(result.groups.length, 0)
    }

    function test_invitations_to_our_account_or_number_can_be_accepted() {
        verify(Groups.canAccept(group("Choir", Groups.Invited)))
        verify(Groups.canAccept(group("Neighbours", Groups.InvitedByNumber)))
        verify(!Groups.canAccept(group("Book club", Groups.Member)))
    }

    function test_untitled_groups_get_a_fallback() {
        compare(Groups.displayTitle(group("", Groups.Member), "Unnamed group"), "Unnamed group")
        compare(Groups.displayTitle(group("Choir", Groups.Member), "Unnamed group"), "Choir")
    }

    function test_groups_path_follows_the_number() {
        compare(Groups.path("+358401234567"), "/io/github/sailfish_telepathy/Signal/358401234567")
    }

    // Messages opens a group's conversation from the account's Telepathy
    // path and the group's id.
    function test_conversation_names_the_account_and_the_group() {
        compare(Groups.conversation(21, group("Choir", Groups.Member)),
                ["/org/freedesktop/Telepathy/Account/signal/signal/signal_21", "Choir-id"])
    }
}
