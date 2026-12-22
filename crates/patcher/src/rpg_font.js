// Fallback for the standard MV and MZ window fonts. Keep original glyph coverage.
(function (id, switchable, encoded) {
    "use strict";
    try {
        if (switchable && localStorage.getItem("kenrori.language." + id) === "original") return;
        if (!window.FontFace || !document.fonts) return;
        var name = "KenroriLocalize_" + id.replace(/-/g, "");
        var font = new FontFace(name, 'url("data:font/sfnt;base64,' + encoded + '")');
        document.fonts.add(font);
        font.load().catch(function () { document.fonts.delete(font); });
        function install() {
            var mz = window.Game_System && Game_System.prototype.mainFontFace;
            var target = mz ? Game_System.prototype : window.Window_Base && Window_Base.prototype;
            var method = mz ? "mainFontFace" : "standardFontFace";
            if (!target || typeof target[method] !== "function") return;
            var previous = target[method];
            target[method] = function () {
                return name + ", " + previous.apply(this, arguments);
            };
        }
        if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", install);
        else install();
    } catch (_) { return; }
})
