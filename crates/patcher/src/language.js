// Kenrori Localize - MV / MZ. The appended argument is JSON data from validated fields.
(function (config) {
    "use strict";
    var key = "kenrori.language." + config[0], active = true, attempts = 0;
    try { active = localStorage.getItem(key) !== "original"; } catch (_) { return; }
    function attach() {
        if (!window.DataManager || !window.Window_TitleCommand || !window.Scene_Title) {
            if (++attempts < 600) setTimeout(attach, 20);
            return;
        }
        var mapId, load = DataManager.onLoad, map = DataManager.loadMapData;
        DataManager.loadMapData = function (id) {
            mapId = id;
            return map.apply(this, arguments);
        };
        DataManager.onLoad = function (obj) {
            if (active && obj) {
                var src;
                if (obj === window.$dataMap && mapId > 0)
                    src = "Map" + ("00" + mapId).slice(-Math.max(3, String(mapId).length)) + ".json";
                else (this._databaseFiles || []).forEach(function (entry) {
                    if (window[entry.name] === obj) src = entry.src;
                });
                var rows = config[2][src];
                if (rows) Object.keys(rows).forEach(function (path) {
                    var parts = path.slice(1).split("/"), field = parts.pop(), node = obj;
                    for (var i = 0; i < parts.length; i++) {
                        if (!node || !Object.prototype.hasOwnProperty.call(node, parts[i])) return;
                        node = node[parts[i]];
                    }
                    if (node && Object.prototype.hasOwnProperty.call(node, field) &&
                        node[field] === rows[path][0]) node[field] = rows[path][1];
                });
            }
            return load.apply(this, arguments);
        };
        var menu = Window_TitleCommand.prototype.makeCommandList;
        Window_TitleCommand.prototype.makeCommandList = function () {
            menu.apply(this, arguments);
            this.addCommand(active ? "Language: " + config[1].toUpperCase() : "Language: Original", "kenrori");
        };
        var title = Scene_Title.prototype.createCommandWindow;
        Scene_Title.prototype.createCommandWindow = function () {
            title.apply(this, arguments);
            var w = this._commandWindow;
            w.setHandler("kenrori", function () {
                try {
                    localStorage.setItem(key, active ? "original" : config[1]);
                    window.location.reload();
                } catch (_) { w.activate(); }
            });
        };
    }
    attach();
})
