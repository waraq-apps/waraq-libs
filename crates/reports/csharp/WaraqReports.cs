// «البلاغات والإصلاحات» for a C# program (Waraq PDF): the twin of the Rust crate waraq-reports, without a screen.
// The host draws the panel (three tabs) and calls these from a background thread; each returns JSON for the page.
//
//   var reports = new WaraqReports("pdf", version, dataDir, () => licenceToken, "https://waraqapps.com");
//   reports.Mine()   -> {"ok":true,"all":false,"items":[...]} | {"ok":true,"offline":true,...kept copy} | {"ok":false,"error":"sign_in"}
//   reports.Fixes()  -> {"ok":true,"versions":[...]}          | the same with "offline":true           | {"ok":false,"error":"offline"}
//   reports.Send("bug", text, pngBase64OrNull) -> {"ok":true,"id":41} | {"ok":false,"error":"busy|empty|sign_in|too_many|offline|refused"}
//
// C# 5, .NET Framework 4: reference System.Web.Extensions.dll.
using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Text;
using System.Web.Script.Serialization;

public class WaraqReports
{
    readonly string product, version, dataDir, apiBase;
    readonly Func<string> token;
    readonly object gate = new object();
    bool busy, unsure;

    public WaraqReports(string product, string version, string dataDir, Func<string> token, string apiBase)
    {
        this.product = product; this.version = version; this.dataDir = dataDir; this.token = token;
        this.apiBase = apiBase.TrimEnd('/');
    }

    static JavaScriptSerializer Json() { return new JavaScriptSerializer { MaxJsonLength = 16 * 1024 * 1024 }; }
    static Dictionary<string, object> Obj(string text)
    {
        try { return Json().DeserializeObject(text) as Dictionary<string, object>; } catch { return null; }
    }
    static string Str(Dictionary<string, object> d, string key)
    {
        object v; return d != null && d.TryGetValue(key, out v) && v != null ? Convert.ToString(v) : "";
    }
    static bool Ok(Dictionary<string, object> d)
    {
        object v; return d != null && d.TryGetValue("ok", out v) && v is bool && (bool)v;
    }
    static string Fail(string error) { return Json().Serialize(new Dictionary<string, object> { { "ok", false }, { "error", error } }); }

    /* whose token it is (the "sub" of its payload): a kept copy is shown to that account only */
    static string Account(string t)
    {
        try
        {
            string b = t.Split('.')[0].Replace('-', '+').Replace('_', '/').TrimEnd('=');
            b += new string('=', (4 - b.Length % 4) % 4);
            return Str(Obj(Encoding.UTF8.GetString(Convert.FromBase64String(b))), "sub");
        }
        catch { return ""; }
    }

    /* error is null on success: "sign_in", "too_many", "offline" or "refused" */
    string Call(string path, string auth, string body, out string error)
    {
        error = null;
        try
        {
            ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
            var req = (HttpWebRequest)WebRequest.Create(apiBase + path);
            req.AllowAutoRedirect = false;
            req.UserAgent = "Waraq/" + product + " " + version;
            req.Timeout = req.ReadWriteTimeout = body == null ? 10000 : 60000;
            if (!string.IsNullOrEmpty(auth)) req.Headers["Authorization"] = "Bearer " + auth;
            if (body != null)
            {
                req.Method = "POST"; req.ContentType = "application/json";
                byte[] bytes = Encoding.UTF8.GetBytes(body); req.ContentLength = bytes.Length;
                using (var s = req.GetRequestStream()) s.Write(bytes, 0, bytes.Length);
            }
            using (var res = (HttpWebResponse)req.GetResponse())
            using (var read = new StreamReader(res.GetResponseStream(), Encoding.UTF8))
            {
                string text = read.ReadToEnd();
                if (res.StatusCode == HttpStatusCode.OK && Ok(Obj(text))) return text;
                error = "refused"; return null;
            }
        }
        catch (WebException e)
        {
            var res = e.Response as HttpWebResponse;
            int code = res == null ? 0 : (int)res.StatusCode;
            error = code == 401 ? "sign_in" : code == 429 ? "too_many" : code == 0 || code >= 500 ? "offline" : "refused";
            return null;
        }
        catch { error = "offline"; return null; }
    }

    string KeptPath(string what) { return Path.Combine(dataDir, "reports-" + product + "-" + what + ".json"); }
    void Keep(string what, string owner, string body)
    {
        try
        {
            Directory.CreateDirectory(dataDir);
            File.WriteAllText(KeptPath(what), Json().Serialize(new Dictionary<string, object> { { "account", owner }, { "body", body } }), new UTF8Encoding(false));
        }
        catch { }
    }
    string Kept(string what, string owner, string error)
    {
        try
        {
            var kept = Obj(File.ReadAllText(KeptPath(what)));
            if (kept == null || Str(kept, "account") != owner) return Fail(error);
            var d = Obj(Str(kept, "body"));
            if (!Ok(d)) return Fail(error);
            d["offline"] = true;
            return Json().Serialize(d);
        }
        catch { return Fail(error); }
    }

    public string Mine()
    {
        string t = token();
        if (string.IsNullOrEmpty(t)) return Fail("sign_in");
        string error, body = Call("/api/feedback/mine?product=" + product, t, null, out error);
        if (body != null) { Keep("mine", Account(t), body); return body; }
        return error == "sign_in" ? Fail(error) : Kept("mine", Account(t), error);
    }

    public string Fixes()
    {
        string error, body = Call("/api/fixes?product=" + product + "&platform=windows", token(), null, out error);
        if (body != null) { Keep("fixes", "", body); return body; }
        return Kept("fixes", "", error);
    }

    /* the number of a report the site already holds: asked before sending again after an answer that never arrived */
    int AlreadySent(string mine, string kind, string text)
    {
        var d = Obj(mine);
        object items;
        if (!Ok(d) || !d.TryGetValue("items", out items) || !(items is IEnumerable)) return 0;
        string v = version.Length > 20 ? version.Substring(0, 20) : version;
        foreach (object o in (IEnumerable)items)
        {
            var r = o as Dictionary<string, object>;
            if (r != null && Str(r, "status") == "new" && Str(r, "type") == kind && Str(r, "text").Trim() == text && Str(r, "version") == v)
                return Convert.ToInt32(r["id"]);
        }
        return 0;
    }

    /* one send at a time; the page also disables its button and replaces the form with the number */
    public string Send(string kind, string text, string pngBase64)
    {
        text = (text ?? "").Trim();
        if (text.Length < 3) return Fail("empty");
        if (text.Length > 4000) text = text.Substring(0, 4000);
        string t = token();
        if (string.IsNullOrEmpty(t)) return Fail("sign_in");
        lock (gate) { if (busy) return Fail("busy"); busy = true; }
        try
        {
            string error;
            if (unsure)
            {
                string mine = Call("/api/feedback/mine?product=" + product, t, null, out error);
                if (mine == null) return Fail(error);
                int sent = AlreadySent(mine, kind, text);
                if (sent > 0) { unsure = false; return Json().Serialize(new Dictionary<string, object> { { "ok", true }, { "id", sent } }); }
            }
            var body = new Dictionary<string, object> { { "product", product }, { "type", kind }, { "text", text }, { "version", version } };
            if (!string.IsNullOrEmpty(pngBase64)) body["shot"] = pngBase64;
            string answer = Call("/api/feedback", t, Json().Serialize(body), out error);
            if (answer == null) { if (error == "offline") unsure = true; return Fail(error); }
            unsure = false;
            return answer;
        }
        finally { lock (gate) busy = false; }
    }
}
