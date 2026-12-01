// The object model, part 3: httpClient, Request, crypto and print.
(function (model) {
  'use strict';
  var call = model.call, hostError = model.hostError;

  // The exchanges of the execution in hand, by id, and how many of them
  // have a callback that has not run yet.
  var exchanges = {};
  var waiting = 0;

  function Request(url, method, headers, body) {
    this.url = url;
    this.method = method || 'GET';
    this.headers = headers || {};
    this.body = body;
  }

  function settle(exchange, outcome) {
    if (exchange.outcome) return;
    exchange.outcome = outcome;
    exchange.response = outcome.ok ? model.held(outcome) : undefined;
    var callback = exchange.callback;
    if (callback) {
      exchange.callback = null;
      waiting -= 1;
      callback(exchange.response, outcome.ok ? undefined : outcome.error);
    }
  }
  function Exchange(id, callback) {
    this.id = id;
    this.callback = callback;
  }
  Exchange.prototype = {
    isComplete: function () {
      if (!this.outcome) {
        var outcome = call('http.poll', this.id);
        if (outcome) settle(this, outcome);
      }
      return !!this.outcome;
    },
    waitForComplete: function () {
      if (!this.outcome) settle(this, call('http.wait', this.id));
    },
    isSuccess: function () { return this.isComplete() && this.outcome.ok; },
    isError: function () { return this.isComplete() && !this.outcome.ok; },
    getResponse: function () { return this.isComplete() ? this.response : undefined; },
    getError: function () { return this.isError() ? this.outcome.error : undefined; }
  };

  function send(request, callback, verb) {
    if (typeof request === 'string') request = new Request(request, verb);
    if (!request || !request.url) throw hostError('httpClient needs a URL or a Request with a url');
    if (callback !== undefined && typeof callback !== 'function') {
      throw hostError('the httpClient callback is not a function');
    }
    var wire = {
      url: String(request.url), method: String(verb || request.method || 'GET'),
      headers: {}, body: request.body === undefined || request.body === null ? '' : String(request.body)
    };
    Object.keys(request.headers || {}).forEach(function (name) {
      wire.headers[name] = String(model.plain(request.headers[name]));
    });
    var exchange = new Exchange(call('http.send', JSON.stringify(wire)), callback);
    exchanges[exchange.id] = exchange;
    if (callback) waiting += 1;
    return exchange;
  }
  model.httpClient = {
    get: function (request, callback) { return send(request, callback, 'GET'); },
    send: function (request, callback) { return send(request, callback); }
  };
  model.Request = Request;
  // After the script's own code: run the callbacks as responses arrive.
  model.drain = function () {
    while (waiting > 0) {
      var outcome = call('http.any');
      settle(exchanges[outcome.id], outcome);
    }
  };
  model.forget = function () { exchanges = {}; waiting = 0; };

  function hash(algorithm) {
    var data = '';
    function digest(encoding) { return call('hash', algorithm, data, encoding); }
    return {
      update: function (value) { data += String(value); },
      digest: function () { return digest('hex'); },
      digest64: function () { return digest('base64'); }
    };
  }
  var names = { 'MD5': 'MD5', 'SHA-1': 'SHA-1', 'SHA-256': 'SHA-256', 'SHA-512': 'SHA-512' };
  function unsupported(name) {
    return function () { throw hostError('crypto.' + name + ' is not supported by this gateway'); };
  }
  model.crypto = {
    getSHA1: function () { return hash('SHA-1'); },
    getSHA256: function () { return hash('SHA-256'); },
    getSHA512: function () { return hash('SHA-512'); },
    getMD5: function () { return hash('MD5'); },
    getHash: function (name) {
      if (!names[name]) throw hostError('crypto.getHash: ' + name + ' is not MD5, SHA-1, SHA-256 or SHA-512');
      return hash(names[name]);
    },
    dateFormat: function (format, zone, time) {
      return call('date', format, zone === undefined ? 'UTC' : zone, time === undefined ? '' : Number(time));
    },
    wsSecRsaSign: unsupported('wsSecRsaSign'),
    wsSecRsaValidate: unsupported('wsSecRsaValidate')
  };
  model.print = function () {
    call('print', Array.prototype.map.call(arguments, String).join(' '));
  };
})(__gwModel);
