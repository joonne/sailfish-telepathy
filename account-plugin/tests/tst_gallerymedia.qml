import QtQuick 2.0
import QtTest 1.0
import "../ui/GalleryMedia.js" as Media

TestCase {
    name: "GalleryMedia"

    // Accounts made before the setting have no value: the connection
    // managers' default, saving, holds.
    function test_saves_to_the_gallery_when_unset() {
        verify(Media.savesToGallery(undefined))
    }

    function test_saves_to_the_gallery_data() {
        return [
            { tag: "on", value: true, saves: true },
            { tag: "off", value: false, saves: false },
            { tag: "off as text", value: "false", saves: false },
            { tag: "on as text", value: "true", saves: true }
        ]
    }

    function test_saves_to_the_gallery(data) {
        compare(Media.savesToGallery(data.value), data.saves)
    }

    function test_key_is_the_telepathy_parameter() {
        compare(Media.key, "telepathy/param-save-to-gallery")
    }
}
