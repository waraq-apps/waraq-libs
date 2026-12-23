// Checks .pptx files against the Open XML schema with Microsoft's own validator (the
// Open XML SDK). It opens no program and draws nothing. Exit code 0 only when every file is clean.
using DocumentFormat.OpenXml;
using DocumentFormat.OpenXml.Packaging;
using DocumentFormat.OpenXml.Validation;

var failed = 0;
foreach (var path in args)
{
    using var doc = PresentationDocument.Open(path, false);
    var validator = new OpenXmlValidator(FileFormatVersions.Office2019);
    var errors = validator.Validate(doc).ToList();
    Console.WriteLine($"{Path.GetFileName(path)}: {errors.Count} schema errors");
    foreach (var e in errors.Take(40))
    {
        Console.WriteLine($"  [{e.ErrorType}] {e.Description} | part {e.Part?.Uri} | {e.Path?.XPath}");
    }
    if (errors.Count > 0)
    {
        failed++;
    }
}
return failed == 0 ? 0 : 1;
