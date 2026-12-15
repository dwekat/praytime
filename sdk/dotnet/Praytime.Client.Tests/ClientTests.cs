using System.Net;
using System.Net.Http.Headers;
using System.Text.Json;
using Microsoft.VisualStudio.TestTools.UnitTesting;

[assembly: Parallelize(Scope = ExecutionScope.MethodLevel)]

namespace Dwekat.Praytime.Client.Tests;

[TestClass]
public sealed class ClientTests
{
    private static readonly TimesRequest Input = new()
    {
        Latitude = 25.2048, Longitude = 55.2708, Date = "2026-12-11"
    };

    private static string Fixture(string name) =>
        File.ReadLines(Path.Combine(AppContext.BaseDirectory, "typescript.jsonl"))
            .Take(500).First(line => line.Contains(name, StringComparison.Ordinal));

    [TestMethod]
    public async Task SendsAuthenticatedGet()
    {
        var handler = new Stub(HttpStatusCode.OK, Fixture("method MWL"));
        using var client = new PraytimeClient("secret", handler);
        var response = await client.GetTimesAsync(Input with
        {
            Timezone = "Asia/Dubai", Method = "MWL", School = "STANDARD",
            LatitudeAdjustment = "ANGLE_BASED", MidnightMode = "STANDARD", Format = "24h", Shafaq = "general"
        });
        Assert.AreEqual("https://api.praytime.io/v1/times?latitude=25.2048&longitude=55.2708&date=2026-12-11" +
            "&timezone=Asia%2FDubai&method=MWL&school=STANDARD&latitudeAdjustment=ANGLE_BASED" +
            "&midnightMode=STANDARD&format=24h&shafaq=general", handler.Url);
        Assert.AreEqual("05:34", response.Times.Fajr.GetString());
        Assert.AreEqual(3, response.Meta.Method.Id);
    }

    [TestMethod]
    public async Task PreservesFloatAndOmitsDefaults()
    {
        var handler = new Stub(HttpStatusCode.OK, Fixture("Auckland numeric hours"));
        using var client = new PraytimeClient("secret", handler);
        var response = await client.GetTimesAsync(Input with { Format = "Float" });
        Assert.AreEqual("https://api.praytime.io/v1/times?latitude=25.2048&longitude=55.2708&date=2026-12-11&format=Float", handler.Url);
        Assert.AreEqual(4.064932825543478, response.Times.Fajr.GetDouble());
    }

    [TestMethod]
    [DataRow(HttpStatusCode.Redirect)]
    [DataRow(HttpStatusCode.Unauthorized)]
    [DataRow(HttpStatusCode.TooManyRequests)]
    [DataRow(HttpStatusCode.ServiceUnavailable)]
    public async Task ReportsStatusWithoutEchoingBodyOrRetrying(HttpStatusCode status)
    {
        var handler = new Stub(status, "secret");
        using var client = new PraytimeClient("secret", handler);
        var exception = await Assert.ThrowsExactlyAsync<PraytimeApiException>(() => client.GetTimesAsync(Input));
        Assert.AreEqual(status, exception.StatusCode);
        Assert.AreEqual(TimeSpan.FromSeconds(45), exception.RetryAfter);
        Assert.DoesNotContain("secret", exception.Message);
        Assert.AreEqual(1, handler.Calls);
    }

    [TestMethod]
    public async Task ChecksHealthWithoutCredentials()
    {
        var handler = new Stub(HttpStatusCode.OK, """{"status":"ok"}""");
        using var client = new PraytimeClient("secret", handler);
        await client.HealthAsync();
        Assert.AreEqual("https://api.praytime.io/health", handler.Url);
    }

    [TestMethod]
    public async Task ExposesSignupDetails()
    {
        using var client = new PraytimeClient("secret", new Stub(HttpStatusCode.Unauthorized,
            """{"message":"Invalid key","signup":"https://praytime.io/portal/sign-up"}"""));
        var error = await Assert.ThrowsExactlyAsync<PraytimeApiException>(() => client.GetTimesAsync(Input));
        Assert.AreEqual("Invalid key", error.ApiMessage);
        Assert.AreEqual("https://praytime.io/portal/sign-up", error.Signup);
    }

    [TestMethod]
    public async Task PreservesFieldErrors()
    {
        using var client = new PraytimeClient("secret", new Stub(HttpStatusCode.BadRequest,
            """{"error":{"method":["unsupported value"]}}"""));
        var error = await Assert.ThrowsExactlyAsync<PraytimeApiException>(() => client.GetTimesAsync(Input));
        Assert.AreEqual("unsupported value", error.FieldErrors["method"][0]);
    }

    [TestMethod]
    public async Task RejectsBadPayloads()
    {
        using var client = new PraytimeClient("secret", new Stub(HttpStatusCode.OK, "{}"));
        await Assert.ThrowsExactlyAsync<JsonException>(() => client.GetTimesAsync(Input));
        using var oversized = new PraytimeClient("secret", new Stub(HttpStatusCode.OK, new string(' ', 65537)));
        await Assert.ThrowsAsync<HttpRequestException>(() => oversized.GetTimesAsync(Input));
    }

    [TestMethod]
    public void RejectsHeaderInjection()
    {
        Assert.Throws<ArgumentException>(() => new PraytimeClient("secret\r\nX-Bad: yes"));
    }

    private sealed class Stub(HttpStatusCode status, string body) : HttpMessageHandler
    {
        public string? Url { get; private set; }
        public int Calls { get; private set; }

        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
        {
            Calls++;
            Assert.AreEqual(HttpMethod.Get, request.Method);
            if (request.RequestUri?.AbsolutePath == "/health")
                Assert.IsNull(request.Headers.Authorization);
            else
                Assert.AreEqual("Bearer secret", request.Headers.Authorization?.ToString());
            Url = request.RequestUri?.AbsoluteUri;
            return Task.FromResult(new HttpResponseMessage(status)
            {
                Content = new StringContent(body),
                Headers = { RetryAfter = new RetryConditionHeaderValue(TimeSpan.FromSeconds(45)) }
            });
        }
    }
}
