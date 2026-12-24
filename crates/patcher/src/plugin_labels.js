// Apply generated parameter labels before the engine calls PluginManager.setup.
(function (config) {
    "use strict";
    try {
        if (localStorage.getItem("kenrori.language." + config[0]) === "original") return;
        var labels = config[2].$plugins;
        Object.keys(labels).forEach(function (path) {
            var parts = path.split("/"), item = window.$plugins[parts[1]], key = parts[3];
            if (parts.length === 4 && parts[2] === "parameters" && item && item.status &&
                Object.prototype.hasOwnProperty.call(item.parameters, key) &&
                item.parameters[key] === labels[path][0]) item.parameters[key] = labels[path][1];
        });
    } catch (_) { return; }
})
