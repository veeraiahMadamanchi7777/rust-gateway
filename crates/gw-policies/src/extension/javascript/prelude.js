// The Apigee JavaScript object model, built on one native function:
// __gw(op, a, b, c) -> JSON text or null. See bindings.rs for the ops.
(function (global) {
  var gw = global.__gw;
  delete global.__gw;
  function call(op, a, b, c) {
    var out = gw(op, String(a === undefined ? '' : a), String(b === undefined ? '' : b),
      String(c === undefined ? '' : c));
    return out === null || out === undefined ? undefined : JSON.parse(out);
  }
  function plain(value) {
    var wrapped = value instanceof String || (value && value.__gwValue === true);
    return wrapped ? value.toString() : value;
  }

  // A header or query parameter value: behaves as its first value (in
  // comparisons, concatenation and string methods), with [index] and
  // length() reaching every value.
  function multiValue(values) {
    var first = values[0];
    var count = function () { return values.length; };
    count.valueOf = count;
    var base = {
      __gwValue: true,
      length: count,
      toString: function () { return first; },
      valueOf: function () { return first; },
      toJSON: function () { return first; }
    };
    values.forEach(function (value, index) { base[index] = value; });
    return new Proxy(base, {
      get: function (target, name) {
        if (typeof name !== 'string' || name in target) return target[name];
        var member = first[name];
        return typeof member === 'function' ? member.bind(first) : member;
      }
    });
  }
  function multiMap(which, kind) {
    function read(name) {
      var values = typeof name === 'string' ? call(kind + '.get', which, name) : undefined;
      return values ? multiValue(values) : undefined;
    }
    return new Proxy({}, {
      get: function (_, name) { return read(name); },
      has: function (_, name) { return read(name) !== undefined; },
      set: function (_, name, value) { call(kind + '.set', which, name, plain(value)); return true; },
      deleteProperty: function (_, name) { call(kind + '.del', which, name); return true; },
      ownKeys: function () { return call(kind + '.names', which); },
      getOwnPropertyDescriptor: function (_, name) {
        var value = read(name);
        return value === undefined ? undefined
          : { value: value, writable: true, enumerable: true, configurable: true };
      }
    });
  }

  // Message content: a string with asJSON and asForm views.
  function content(which) {
    var text = call('f.get', which, 'content');
    var view = new String(text);
    Object.defineProperty(view, 'asJSON', { get: function () { return JSON.parse(text); } });
    Object.defineProperty(view, 'asForm', { get: function () { return multiMap(which, 'form'); } });
    return view;
  }
  function field(target, which, name, as) {
    Object.defineProperty(target, as || name, {
      enumerable: true,
      get: function () { return name === 'content' ? content(which) : call('f.get', which, name); },
      set: function (value) { call('f.set', which, name, JSON.stringify(plain(value))); }
    });
  }
  function message(which) {
    var m = { headers: multiMap(which, 'h'), queryParams: multiMap(which, 'q') };
    field(m, which, 'content');
    field(m, which, 'content', 'body');
    field(m, which, 'method');
    field(m, which, 'path');
    field(m, which, 'url');
    var status = {};
    field(status, which, 'status', 'code');
    field(status, which, 'reason', 'message');
    status.valueOf = function () { return status.code; };
    status.toString = function () { return String(status.code); };
    Object.defineProperty(m, 'status', {
      enumerable: true,
      get: function () { return status; },
      set: function (code) { status.code = code; }
    });
    return m;
  }

  global.request = message('request');
  global.response = message('response');
  global.context = {
    getVariable: function (name) {
      var value = call('var.get', name);
      return value === undefined ? null : value;
    },
    setVariable: function (name, value) {
      value = plain(value);
      if (value === undefined || value === null) return call('var.remove', name);
      if (typeof value === 'object') value = JSON.stringify(value);
      call('var.set', name, JSON.stringify(value));
    },
    removeVariable: function (name) { call('var.remove', name); },
    flow: call('flow'),
    session: {},
    proxyRequest: global.request,
    targetRequest: global.request,
    proxyResponse: global.response,
    targetResponse: global.response
  };
  global.properties = JSON.parse(global.__properties);
  delete global.__properties;
  global.print = function () {
    call('print', Array.prototype.map.call(arguments, String).join(' '));
  };
})(globalThis);
