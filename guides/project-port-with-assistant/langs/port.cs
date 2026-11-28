// The C# side of the habits on the porting page.
using System;
using System.Text;

try
{
    Console.WriteLine($"int.Parse(\" 3\"): {int.Parse(" 3")}");
}
catch (FormatException e)
{
    Console.WriteLine($"int.Parse(\" 3\") throws: {e.Message}");
}
string name = "Đặng Thu Hà";
Console.WriteLine($"name.Length: {name.Length} UTF-16 units, {Encoding.UTF8.GetByteCount(name)} UTF-8 bytes");
