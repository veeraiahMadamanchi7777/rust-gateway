// The object model, part 4: the globals a script sees and the function
// that runs a compiled script once.
(function (global, model) {
  'use strict';
  var fixedProperties = JSON.parse(global.__properties);
  delete global.__properties;
  delete global.__gwModel;

  var names = ['context', 'request', 'response', 'crypto', 'print', 'properties', 'httpClient', 'Request'];
  var shared = {
    context: Object.freeze(model.context), request: model.request, response: model.response,
    crypto: Object.freeze(model.crypto), print: model.print,
    properties: Object.freeze(Object.assign({}, fixedProperties)),
    httpClient: Object.freeze(model.httpClient), Request: model.Request
  };
  names.forEach(function (name) {
    Object.defineProperty(global, name, { value: shared[name], writable: false, enumerable: true });
  });

  // Run `main` (the policy's scripts, compiled as one function that takes
  // the object model as its arguments), then the httpClient callbacks.
  // Whatever the script left on the global object is removed, so nothing
  // passes from one request to the next.
  var baseline;
  global.__gwRun = function (main) {
    model.forget();
    model.begin();
    try {
      main.call(global, shared.context, shared.request, shared.response, shared.crypto,
        shared.print, Object.assign({}, fixedProperties), shared.httpClient, shared.Request);
      model.drain();
    } finally {
      model.forget();
      Object.getOwnPropertyNames(global).forEach(function (name) {
        if (!baseline.has(name)) delete global[name];
      });
      model.end();
    }
  };
  baseline = new Set(Object.getOwnPropertyNames(global));
})(globalThis, __gwModel);
