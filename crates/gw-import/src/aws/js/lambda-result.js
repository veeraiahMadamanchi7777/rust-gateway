// Written by `rust-gateway import aws`: the response from the function's
// result, as Lambda's Invoke API returned it. A result with a statusCode
// gives the status, headers (and, for payload 1.0, multiValueHeaders;
// for 2.0, cookies) and body; for 2.0, any other JSON is the body of a
// 200 application/json response. A malformed result, a function error
// (X-Amz-Function-Error) and an error of the Invoke API itself are
// answered 502 {"message": "Internal server error"}.
//
// Written from knowledge of API Gateway, not checked against AWS. Several
// values of one header (several cookies too) are sent as one header line,
// joined with ", ". A base64 body is decoded as UTF-8 text.
// What differs per method, set by the method's flow.
function lambda(name) {
  var value = context.getVariable('lambda.' + name);
  return value === null || value === undefined ? '' : String(value);
}
var version = lambda('payloadVersion');

function clear() {
  Object.keys(response.headers).forEach(function (name) { delete response.headers[name]; });
}

function fail() {
  clear();
  response.status.code = 502;
  response.status.message = 'Bad Gateway';
  response.headers['Content-Type'] = 'application/json';
  response.content = '{"message": "Internal server error"}';
}

var ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
function fromBase64(text) {
  var bytes = [], bits = 0, value = 0;
  for (var i = 0; i < text.length; i++) {
    var index = ALPHABET.indexOf(text.charAt(i));
    if (index < 0) continue;
    value = (value << 6) | index;
    bits += 6;
    if (bits >= 8) { bits -= 8; bytes.push((value >> bits) & 0xff); }
  }
  var escaped = bytes.map(function (b) { return '%' + (b < 16 ? '0' : '') + b.toString(16); });
  return decodeURIComponent(escaped.join(''));
}

function headersOf(result) {
  var all = {};
  var plain = result.headers || {};
  Object.keys(plain).forEach(function (name) { all[name] = [String(plain[name])]; });
  if (version !== '2.0') {
    var multi = result.multiValueHeaders || {};
    Object.keys(multi).forEach(function (name) { all[name] = multi[name].map(String); });
  } else if (Array.isArray(result.cookies) && result.cookies.length) {
    all['Set-Cookie'] = result.cookies.map(String);
  }
  return all;
}

function apply(result) {
  var code = Number(result.statusCode);
  var body = result.body;
  var badBody = body !== undefined && body !== null && typeof body !== 'string';
  if (!(code >= 100 && code <= 599) || Math.floor(code) !== code || badBody) return fail();
  if (body && result.isBase64Encoded === true) {
    try { body = fromBase64(body); } catch (e) { return fail(); }
  }
  var headers = headersOf(result);
  clear();
  response.status.code = code;
  response.status.message = '';
  Object.keys(headers).forEach(function (name) { response.headers[name] = headers[name].join(', '); });
  if (!response.headers['Content-Type']) response.headers['Content-Type'] = 'application/json';
  response.content = body === undefined || body === null ? '' : body;
}

function answer() {
  if (Number(response.status.code) !== 200 || response.headers['X-Amz-Function-Error'] !== undefined) {
    return fail();
  }
  var text = String(response.content), result;
  try { result = JSON.parse(text); } catch (e) { return fail(); }
  var shaped = result !== null && typeof result === 'object' && !Array.isArray(result) &&
    result.statusCode !== undefined;
  if (shaped) return apply(result);
  if (version !== '2.0') return fail();
  clear();
  response.status.code = 200;
  response.status.message = 'OK';
  response.headers['Content-Type'] = 'application/json';
  response.content = text;
}

answer();
