using System.Net;
using System.Net.Http.Headers;
using System.Text.Json;

namespace Dwekat.Praytime.Client;

public sealed class PraytimeClient : IDisposable
{
    private static readonly JsonSerializerOptions Json = new()
    {
        PropertyNameCaseInsensitive = true,
        RespectNullableAnnotations = true,
        RespectRequiredConstructorParameters = true,
        MaxDepth = 16
    };

    private readonly HttpClient http;
    private readonly AuthenticationHeaderValue authorization;

    public PraytimeClient(string key) : this(key, null) { }

    internal PraytimeClient(string key, HttpMessageHandler? handler)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(key);
        if (key.Length > 512 || key.Any(c => c is < '!' or > '~'))
            throw new ArgumentException("Invalid API key.", nameof(key));

        authorization = new AuthenticationHeaderValue("Bearer", key);
        http = new HttpClient(handler ?? new SocketsHttpHandler
        {
            AllowAutoRedirect = false,
            UseCookies = false,
            PooledConnectionLifetime = TimeSpan.FromMinutes(5)
        })
        {
            Timeout = TimeSpan.FromSeconds(10),
            MaxResponseContentBufferSize = 65536,
            DefaultRequestHeaders = { Accept = { new MediaTypeWithQualityHeaderValue("application/json") } }
        };
    }

    public async Task<TimesResponse> GetTimesAsync(TimesRequest request, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(request);
        using var message = new HttpRequestMessage(HttpMethod.Get, request.BuildUri());
        message.Headers.Authorization = authorization;
        return await SendAsync<TimesResponse>(message, cancellationToken).ConfigureAwait(false);
    }

    public async Task HealthAsync(CancellationToken cancellationToken = default)
    {
        using var message = new HttpRequestMessage(HttpMethod.Get, "https://api.praytime.io/health");
        var health = await SendAsync<HealthResponse>(message, cancellationToken).ConfigureAwait(false);
        if (health.Status != "ok")
            throw new JsonException("Unexpected Praytime health status.");
    }

    private async Task<T> SendAsync<T>(HttpRequestMessage message, CancellationToken cancellationToken)
    {
        using var response = await http.SendAsync(message, cancellationToken).ConfigureAwait(false);
        var body = await response.Content.ReadAsByteArrayAsync(cancellationToken).ConfigureAwait(false);
        if (response.StatusCode != HttpStatusCode.OK)
            throw new PraytimeApiException(response.StatusCode, response.Headers.RetryAfter?.Delta, ParseError(body));

        return JsonSerializer.Deserialize<T>(body, Json) ?? throw new JsonException("Expected a JSON object.");
    }

    private static ErrorResponse? ParseError(byte[] body)
    {
        try
        {
            return JsonSerializer.Deserialize<ErrorResponse>(body, Json);
        }
        catch (JsonException)
        {
            // Proxies can return non-JSON errors. Preserve the HTTP status.
            return null;
        }
    }

    private sealed record HealthResponse(string Status);

    public void Dispose() => http.Dispose();
}

internal sealed record ErrorResponse(string? Message = null, string? Signup = null,
    Dictionary<string, string[]>? Error = null);

public sealed class PraytimeApiException : HttpRequestException
{
    internal PraytimeApiException(HttpStatusCode status, TimeSpan? retryAfter, ErrorResponse? error)
        : base($"Praytime API returned HTTP {(int)status}.", null, status)
    {
        RetryAfter = retryAfter;
        FieldErrors = error?.Error ?? [];
        ApiMessage = error?.Message;
        Signup = error?.Signup;
    }

    public string? ApiMessage { get; }
    public string? Signup { get; }
    public TimeSpan? RetryAfter { get; }
    public IReadOnlyDictionary<string, string[]> FieldErrors { get; }
}
