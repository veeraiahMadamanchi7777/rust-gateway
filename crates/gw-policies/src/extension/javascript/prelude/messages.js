// The object model, part 2: request and response objects. A message is
// seen through an `access` object, so the same code serves the messages
// of the flow (each read and write goes to the gateway) and the response
// of an httpClient exchange (held in the engine).
(function (model) {
  'use strict';
  var call = model.call, plain = model.plain;

  // A header or query parameter value: behaves as its first value (in
  // comparisons, concatenation and string methods), with [index] and
  // length() reaching every value.
  function multiValue(values) {
    var first = values[0];
    var count = function () { return values.length; };
    count.valueOf = count;
    var base = {
      gwValue: true,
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
  function multiMap(access, kind) {
    function read(name) {
      var values = typeof name === 'string' ? access.values(kind, name) : undefined;
      return values && values.length ? multiValue(values) : undefined;
    }
    return new Proxy({}, {
      get: function (_, name) { return read(name); },
      has: function (_, name) { return read(name) !== undefined; },
      set: function (_, name, value) { access.set(kind, name, plain(value)); return true; },
      deleteProperty: function (_, name) { access.remove(kind, name); return true; },
      ownKeys: function () { return access.names(kind); },
      getOwnPropertyDescriptor: function (_, name) {
        var value = read(name);
        return value === undefined ? undefined
          : { value: value, writable: true, enumerable: true, configurable: true };
      }
    });
  }

  // asXML: the document without its comments when used as a string, and
  // its elements by name (and attributes as ['@name']) when walked.
  function xmlNode(node, asText) {
    function children(name) {
      var found = node.c.filter(function (child) { return child.n === name; });
      var views = found.map(function (child) { return xmlNode(child, child.t); });
      return views.length === 0 ? undefined : views.length === 1 ? views[0] : views;
    }
    return new Proxy({}, {
      get: function (_, name) {
        if (name === Symbol.toPrimitive) return function () { return asText; };
        if (name === 'toString' || name === 'valueOf' || name === 'toJSON') return function () { return asText; };
        if (typeof name !== 'string') return undefined;
        if (name.charAt(0) === '@') return node.a[name.slice(1)];
        return children(name);
      }
    });
  }
  function xmlView(source) {
    var parsed = call('xml', source);
    return xmlNode(parsed.root || { n: '', a: {}, c: [], t: '' }, parsed.cleaned);
  }

  // Message content: a string with asJSON, asXML and asForm views.
  function content(access) {
    var source = access.field('content');
    var view = new String(source);
    Object.defineProperty(view, 'asJSON', { get: function () { return JSON.parse(source); } });
    Object.defineProperty(view, 'asXML', { get: function () { return xmlView(source); } });
    Object.defineProperty(view, 'asForm', { get: function () { return multiMap(access, 'form'); } });
    return view;
  }
  function field(target, access, name, as) {
    Object.defineProperty(target, as || name, {
      enumerable: true,
      get: function () { return name === 'content' ? content(access) : access.field(name); },
      set: function (value) { access.put(name, plain(value)); }
    });
  }
  function message(access) {
    var m = { headers: multiMap(access, 'h'), queryParams: multiMap(access, 'q') };
    ['content', 'method', 'path', 'url'].forEach(function (name) { field(m, access, name); });
    field(m, access, 'content', 'body');
    var status = { gwValue: true };
    field(status, access, 'status', 'code');
    field(status, access, 'reason', 'message');
    status.valueOf = function () { return status.code; };
    status.toString = function () { return String(status.code); };
    Object.defineProperty(m, 'status', {
      enumerable: true,
      get: function () { return status; },
      set: function (code) { status.code = code; }
    });
    return m;
  }

  // A message of the flow: `which` is `request` or `response`.
  function live(which) {
    return message({
      values: function (kind, name) { return call(kind + '.get', which, name); },
      set: function (kind, name, value) { call(kind + '.set', which, name, value); },
      remove: function (kind, name) { call(kind + '.del', which, name); },
      names: function (kind) { return call(kind + '.names', which); },
      field: function (name) { return call('f.get', which, name); },
      put: function (name, value) { call('f.set', which, name, JSON.stringify(value)); }
    });
  }
  // A message held here: `data` has status, reason, body and headers as
  // [name, value] pairs.
  function held(data) {
    var fields = { content: data.body || '', status: data.status, reason: data.reason };
    function matching(name) {
      var wanted = String(name).toLowerCase();
      return data.headers.filter(function (pair) { return pair[0].toLowerCase() === wanted; });
    }
    return message({
      values: function (kind, name) {
        return kind === 'h' ? matching(name).map(function (pair) { return pair[1]; }) : [];
      },
      set: function (kind, name, value) {
        if (kind !== 'h') return;
        this.remove(kind, name);
        data.headers.push([name, String(value)]);
      },
      remove: function (kind, name) {
        var gone = matching(name);
        data.headers = data.headers.filter(function (pair) { return gone.indexOf(pair) < 0; });
      },
      names: function (kind) {
        return kind === 'h' ? data.headers.map(function (pair) { return pair[0]; }) : [];
      },
      field: function (name) { return fields[name]; },
      put: function (name, value) { fields[name] = value; }
    });
  }

  model.request = live('request');
  model.response = live('response');
  model.held = held;
  ['proxyRequest', 'targetRequest'].forEach(function (name) { model.context[name] = model.request; });
  ['proxyResponse', 'targetResponse'].forEach(function (name) { model.context[name] = model.response; });
})(__gwModel);
