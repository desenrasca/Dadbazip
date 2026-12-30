using System;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using System.Collections.Generic;
using Microsoft.Win32;
#if MOCK
using Key=MemoryKey;
using Root=MemoryRegistry;
#else
using Key=Microsoft.Win32.RegistryKey;
using Root=Microsoft.Win32.Registry;
#endif
partial class Hiraku {
 static string Command(bool saved){return "\""+Application.ExecutablePath+"\" "+(saved?"--saved":"--here")+" \"%1\"";}
 static IEnumerable<string> Verbs(){
  foreach(string ext in new[]{"zip","7z","rar"})foreach(string suffix in new[]{"Here","Saved"})
   yield return @"Software\Classes\SystemFileAssociations\."+ext+@"\shell\HirakuTrial26"+suffix;
 }
 static string LabelFor(bool saved){return saved?"Dadbazip  •  登録先に解凍":"Dadbazip  •  ここに解凍";}
 static bool EqualValue(Key k,string name,string expected){
  return k.GetValueNames().Contains(name)&&k.GetValueKind(name)==RegistryValueKind.String&&expected.Equals(k.GetValue(name));
 }
 static bool Present(string path){
  bool saved=path.EndsWith("Saved",StringComparison.Ordinal);
  using(var k=Root.CurrentUser.OpenSubKey(path)){
   if(k==null)return false;
   using(var c=k.OpenSubKey("command")){
    if(k.ValueCount!=3||!k.GetSubKeyNames().SequenceEqual(new[]{"command"})||
       !EqualValue(k,"Owner",Application.ExecutablePath)||!EqualValue(k,"",LabelFor(saved))||
       !EqualValue(k,"MultiSelectModel","Document")||c==null||c.ValueCount!=1||c.SubKeyCount!=0||
       !EqualValue(c,"",Command(saved)))throw new IOException("競合");
    return true;
   }
  }
 }
 static string ShellState(){
  try{
   int n=Verbs().Count(Present);
   return n==0?"未登録":n==6?"登録済み":"一部のみ登録";
  }catch(IOException){return "別の版または競合あり";}catch{return "確認できません";}
 }
 static void ChangeVerb(string path,bool install){
  if(Present(path)==install)throw new IOException();
  bool saved=path.EndsWith("Saved",StringComparison.Ordinal);
  if(install){
   using(var k=Root.CurrentUser.CreateSubKey(path)){
    if(k.ValueCount!=0||k.SubKeyCount!=0)throw new IOException();
    k.SetValue("Owner",Application.ExecutablePath);
    k.SetValue("",LabelFor(saved));k.SetValue("MultiSelectModel","Document");
    using(var sub=k.CreateSubKey("command")){
     if(sub.ValueCount!=0||sub.SubKeyCount!=0)throw new IOException();
     sub.SetValue("",Command(saved));
    }
   }
  }else{
   using(var k=Root.CurrentUser.OpenSubKey(path,true)){
    if(k==null||!Present(path))throw new IOException();
    k.DeleteSubKey("command");
   }
   Root.CurrentUser.DeleteSubKey(path);
  }
 }
 static void Shell(bool install){
  Locked(delegate{
   // Complete the preflight before any writes. Roll back complete verbs only.
   var changes=Verbs().Where(p=>Present(p)!=install).ToArray();
   var done=new Stack<string>();
   try{
    foreach(var path in changes){ChangeVerb(path,install);done.Push(path);}
    if(Verbs().Any(p=>Present(p)!=install))throw new IOException();
   }catch{
    foreach(var p in done)try{ChangeVerb(p,!install);}catch{}
    throw;
   }
   return true;
  });
 }
}