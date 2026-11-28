using System;
using System.Collections.Generic;
using System.Text.Json;

namespace BanglaHost.Donation.Core;

public enum DiagnosticLevel
{
    Info,
    Warn,
    Error
}

public sealed record DiagnosticEvent(long Sequence, DiagnosticLevel Level, string Category, string Message);

public sealed class DiagnosticsLogger
{
    private readonly List<DiagnosticEvent> _events = new();
    private readonly object _lock = new();
    private readonly int _capacity;
    private long _nextSeq = 1;

    public DiagnosticsLogger(int capacity = 256)
    {
        _capacity = Math.Max(16, capacity);
    }

    public void Log(DiagnosticLevel level, string category, string message)
    {
        string safeCat = SecurityGuard.RedactSensitiveText(category);
        string safeMsg = SecurityGuard.RedactSensitiveText(message);
        lock (_lock)
        {
            if (_events.Count >= _capacity)
            {
                _events.RemoveAt(0);
            }
            _events.Add(new DiagnosticEvent(_nextSeq++, level, safeCat, safeMsg));
        }
    }

    public IReadOnlyList<DiagnosticEvent> GetEvents()
    {
        lock (_lock)
        {
            return _events.ToArray();
        }
    }

    public string ExportSanitizedJson(string sdkVersion, string environment)
    {
        IReadOnlyList<DiagnosticEvent> snapshot = GetEvents();
        var payload = new
        {
            sdk_version = sdkVersion,
            environment,
            privacy_guarantee = "Secrets, credentials, card numbers, and personal donor details are excluded/redacted.",
            events = snapshot
        };
        return JsonSerializer.Serialize(payload, new JsonSerializerOptions { WriteIndented = true });
    }
}
