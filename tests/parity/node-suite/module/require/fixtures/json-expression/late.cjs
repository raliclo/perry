exports.late = () => require("./late.json").v; exports.same = () => require("./late.json") === require("./late.json");
