// Written by `rust-gateway import aws`: the Lambda proxy event of the
// request (payload format 1.0 or 2.0), sent to Lambda's Invoke API as the
// request itself: POST, the event as its JSON body, no other header, no
// query string and no path after the target's URL. The gateway signs the
// call (the target's <AwsSigV4>).
//
// The event's shape is written from knowledge of API Gateway, not checked
// against AWS. Not sent: requestContext.authorizer, accountId,
// resourceId, the caller's identity beyond its address and user agent;
// bodies are sent as text (isBase64Encoded is always false).
// What differs per method, set by the method's flow.
function lambda(name) {
  var value = context.getVariable('lambda.' + name);
  return value === null || value === undefined ? '' : String(value);
}
var version = lambda('payloadVersion');
var stage = lambda('stage');
var stageVariables = lambda('stageVariables') ? JSON.parse(lambda('stageVariables')) : null;
if (stageVariables && Object.keys(stageVariables).length === 0) stageVariables = null;

function valuesOf(map) {
  var all = {};
  Object.keys(map).forEach(function (name) {
    var value = map[name], list = [];
    for (var i = 0; i < value.length(); i++) list.push(String(value[i]));
    all[name] = list;
  });
  return all;
}

function emptyAsNull(object) {
  return Object.keys(object).length === 0 ? null : object;
}

// The path parameters of the resource path, by name; `{name+}` takes the
// rest of the path.
function pathParameters(resource, path) {
  var names = resource.split('/'), parts = path.split('/'), found = {};
  for (var i = 0; i < names.length; i++) {
    var match = /^\{(.+?)(\+)?\}$/.exec(names[i]);
    if (!match) continue;
    if (match[2]) { found[match[1]] = parts.slice(i).join('/'); break; }
    if (parts[i] !== undefined) found[match[1]] = decodeURIComponent(parts[i]);
  }
  return emptyAsNull(found);
}

var MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
function two(n) { return (n < 10 ? '0' : '') + n; }
// 30/Aug/2015:12:36:00 +0000
function clf(epoch) {
  var d = new Date(epoch);
  return two(d.getUTCDate()) + '/' + MONTHS[d.getUTCMonth()] + '/' + d.getUTCFullYear() + ':' +
    two(d.getUTCHours()) + ':' + two(d.getUTCMinutes()) + ':' + two(d.getUTCSeconds()) + ' +0000';
}

var headers = valuesOf(request.headers);
var query = valuesOf(request.queryParams);
var suffix = String(context.getVariable('proxy.pathsuffix') || '/');
var fullPath = String(request.path);
var epoch = Number(context.getVariable('system.timestamp'));
var body = String(request.content);
var method = String(request.method);
var sourceIp = context.getVariable('client.ip');
var protocol = 'HTTP/' + (context.getVariable('request.version') || '1.1');
var requestId = context.getVariable('messageid');
var host = headers.Host || headers.host;
var userAgent = headers['User-Agent'] || headers['user-agent'];
function first(list) { return list ? list[0] : null; }
function last(list) { return list ? list[list.length - 1] : null; }

function eventV1() {
  var single = function (all) {
    var one = {};
    Object.keys(all).forEach(function (name) { one[name] = last(all[name]); });
    return emptyAsNull(one);
  };
  var event = {
    resource: lambda('resource'),
    path: suffix,
    httpMethod: method,
    headers: single(headers),
    multiValueHeaders: emptyAsNull(headers),
    queryStringParameters: single(query),
    multiValueQueryStringParameters: emptyAsNull(query),
    pathParameters: pathParameters(lambda('resource'), suffix),
    stageVariables: stageVariables,
    requestContext: {
      resourcePath: lambda('resource'),
      httpMethod: method,
      path: fullPath,
      stage: stage,
      requestId: requestId,
      requestTime: clf(epoch),
      requestTimeEpoch: epoch,
      protocol: protocol,
      apiId: lambda('apiId') || null,
      domainName: first(host),
      identity: { sourceIp: sourceIp, userAgent: first(userAgent) }
    },
    body: body === '' ? null : body,
    isBase64Encoded: false
  };
  if (lambda('httpApi') === 'true') event.version = '1.0';
  return event;
}

function eventV2() {
  var joined = {}, cookies = [];
  Object.keys(headers).forEach(function (name) {
    var lower = name.toLowerCase();
    if (lower === 'cookie') {
      headers[name].forEach(function (line) {
        line.split(';').forEach(function (part) { if (part.trim()) cookies.push(part.trim()); });
      });
      return;
    }
    joined[lower] = (joined[lower] ? joined[lower] + ',' : '') + headers[name].join(',');
  });
  var params = {}, raw = [];
  Object.keys(query).forEach(function (name) {
    params[name] = query[name].join(',');
    query[name].forEach(function (value) {
      raw.push(encodeURIComponent(name) + '=' + encodeURIComponent(value));
    });
  });
  var event = {
    version: '2.0',
    routeKey: lambda('routeKey'),
    rawPath: fullPath,
    rawQueryString: raw.join('&'),
    headers: joined,
    requestContext: {
      apiId: lambda('apiId') || undefined,
      domainName: first(host),
      domainPrefix: first(host) ? String(first(host)).split('.')[0] : undefined,
      http: { method: method, path: fullPath, protocol: protocol, sourceIp: sourceIp, userAgent: first(userAgent) },
      requestId: requestId,
      routeKey: lambda('routeKey'),
      stage: stage,
      time: clf(epoch),
      timeEpoch: epoch
    },
    isBase64Encoded: false
  };
  if (cookies.length) event.cookies = cookies;
  if (Object.keys(params).length) event.queryStringParameters = params;
  var found = pathParameters(lambda('resource'), suffix);
  if (found) event.pathParameters = found;
  if (stageVariables) event.stageVariables = stageVariables;
  if (body !== '') event.body = body;
  return event;
}

var event = version === '2.0' ? eventV2() : eventV1();
Object.keys(request.headers).forEach(function (name) { delete request.headers[name]; });
request.headers['Content-Type'] = 'application/json';
request.method = 'POST';
request.content = JSON.stringify(event);
context.setVariable('target.copy.pathsuffix', false);
context.setVariable('target.copy.queryparams', false);
