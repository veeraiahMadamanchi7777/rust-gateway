// The object model, part 1: the bridge to the gateway and the context
// object. Everything here is created once per engine and holds no data
// of a request; each call goes to the gateway for the request in hand.
globalThis.__gwModel = (function (global) {
  'use strict';
  var native = global.__gw;
  delete global.__gw;

  function hostError(message, security) {
    var error = new Error(message);
    error.gwHost = true;
    error.gwSecurity = !!security;
    return error;
  }
  function text(value) { return value === undefined || value === null ? '' : String(value); }
  // A call into the gateway. Results travel as JSON; a result that starts
  // with a NUL character is an error raised by the object model.
  function call(op, a, b, c) {
    var out = native(op, text(a), text(b), text(c));
    if (out === null || out === undefined) return undefined;
    if (out.charCodeAt(0) === 0) throw hostError(out.slice(1));
    return JSON.parse(out);
  }
  // A header value, a status and the like: an object that stands for a
  // plain value.
  function plain(value) {
    var wrapped = value instanceof String || (value && value.gwValue === true);
    return wrapped ? value.valueOf() : value;
  }

  var session = {};
  var context = {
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
    removeVariable: function (name) { call('var.remove', name); }
  };
  Object.defineProperty(context, 'flow', { enumerable: true, get: function () { return call('flow'); } });
  Object.defineProperty(context, 'session', { enumerable: true, get: function () { return session; } });

  // What a Rhino script can reach of the Java runtime, and this engine
  // does not have.
  ['Packages', 'java', 'javax', 'importPackage', 'importClass', 'JavaImporter'].forEach(function (name) {
    Object.defineProperty(global, name, {
      get: function () { throw hostError('access to ' + name + ' is not permitted', true); }
    });
  });

  return {
    call: call, plain: plain, hostError: hostError, context: context,
    // Called around every execution.
    begin: function () { session = call('session.load') || {}; },
    end: function () {
      var saved;
      try { saved = JSON.stringify(session); } catch (e) { saved = '{}'; }
      session = {};
      call('session.save', saved);
    }
  };
})(globalThis);
