# Marketplace

In the tame.gg edition, click the **Spotifast** badge beside Home, choose **Marketplace**
in the account menu, or find it in the command palette. Use **Active** to see
your selections. All bundled items work offline. Your choices are saved in
the `marketplace` section of `settings.json` on this computer.

## Lyrics

Choose one style, then press **L** for the lyrics panel or **F** for full
screen. Choose **Disable** to restore the standard style.

* **Spicy Glow** uses warm highlights and a sharper sweep through each timed
  word, inspired by [Spicy Lyrics](https://github.com/Spikerko/spicy-lyrics).
* **Silk** uses larger white text, soft fades and a gentle lift inspired by
  Apple Music. Neither style needs an Apple Music account.

Both styles shade the blurred full-screen cover with moving colour. Reduced
motion keeps the colour still and switches words without a sweep. MilkDrop
retains its own background. Word animation requires word timestamps, such
as those in enhanced LRC. Tracks with line timestamps still follow each
line, right-to-left lines retain their normal layout, and plain lyrics
keep their existing scrolling. These styles use Spotifast’s existing lyric
sources.

## Themes

Choose **Apply** to try a palette. Disabling it restores your previous theme,
including any custom file or light and dark pair. Choosing a theme directly in
Settings clears the marketplace override.

To import a [Spicetify theme](https://github.com/spicetify/spicetify-themes),
open **Themes → Import Spicetify palettes** and paste the contents of its
`color.ini` file. Select **Save** beside a scheme and **Apply** on its card.
Open the same importer to remove a saved palette. Only the name and colours
of each saved palette are kept. The importer accepts named sections with
six-digit hex values for `main`, `text`, and either `accent` or `button`.
It also reads `sidebar`, `card` and `player`. It skips incomplete or
low-contrast schemes and substitutes legible colours for unreadable surfaces.
It does not load CSS, JavaScript, files referenced in the text or remote code.

## Extensions

* **Volume percentage** shows the level beside the volume slider.
* **Time remaining** replaces total duration with a countdown.
* **Music only** hides podcast suggestions and show shortcuts on Home.
  Your library and subscriptions stay intact.
