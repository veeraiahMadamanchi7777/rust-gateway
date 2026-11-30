var verb = context.getVariable("request.verb");
var suffix = context.getVariable("proxy.pathsuffix");
context.setVariable("request.header.X-Trace", properties.prefix + ":" + verb + ":" + suffix);
