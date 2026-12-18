.pragma library

// The account setting saying whether received media are also saved to the
// gallery: the connection managers' save-to-gallery parameter.
var key = "telepathy/param-save-to-gallery"

// Whether the setting's value saves media to the gallery: unset means the
// connection managers' default, saving.
function savesToGallery(value) {
    return value !== false && value !== "false"
}
