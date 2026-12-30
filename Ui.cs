using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Security.Cryptography;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Microsoft.Win32;

[assembly:System.Reflection.AssemblyProduct("Dadbazip")]
[assembly:System.Reflection.AssemblyVersion("0.7.0.0")]
[assembly:System.Reflection.AssemblyInformationalVersion("0.7.0-rc.3")]
[assembly:System.Reflection.AssemblyFileVersion("0.7.0.0")]
public partial class Hiraku:Form {
 public delegate int Stop();
 [DllImport("HirakuCore.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int hiraku40(string src,int n,string dst,int m,IntPtr pass,Stop stop,ulong limit,[Out]char[] result,[Out]char[] residual,out ulong used,int protect,out IntPtr pins);
 [DllImport("HirakuCore.dll",ExactSpelling=true)]
 static extern void release_output(IntPtr pins);
 sealed class Lease:IDisposable{
  public IntPtr Pins;
  public FileStream Source;
  public void Dispose(){
   if(Pins!=IntPtr.Zero){release_output(Pins);Pins=IntPtr.Zero;}
   if(Source!=null)Source.Dispose();
  }
 }
 [DllImport("HirakuCore.dll",ExactSpelling=true)]
 static extern int core_version();
 public static bool CoreReady(){try{return core_version()==600;}catch{return false;}}
 [DllImport("HirakuCore.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 internal static extern int recycle(string path,int n,[In]uint[] id);
 [DllImport("kernel32.dll",SetLastError=true)]
 static extern bool GetFileInformationByHandle(Microsoft.Win32.SafeHandles.SafeFileHandle file,[Out]uint[] info);
 [DllImport("HirakuCore.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 public static extern int can_recycle(string path,int n,[In]uint[] id);
 [DllImport("HirakuCore.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int safe_path(string path,int n);
 public static string Home=AppDomain.CurrentDomain.BaseDirectory;
 public static string Config=Path.Combine(Home,"Hiraku.settings");
 public static List<string> Folders=new List<string>();
 public static List<string> Secrets=new List<string>();
 public static bool Bin,OpenAfter=true;
 public static string Seal(string password){
  var data=Encoding.Unicode.GetBytes(password);
  try{return Convert.ToBase64String(ProtectedData.Protect(data,null,DataProtectionScope.CurrentUser));}
  finally{Array.Clear(data,0,data.Length);}
 }
 public sealed class Answer {
  public string Password,Name;
  public bool Remember;
 }
 public sealed class Outcome {
  public string Published="",Staging="";
  // Keep the 0.3.3 single-path result for older callers.
  public string Output {get{return Code==7?Staging:Published;}}
  public string CleanupWarning {
   get{
    string summary=Published.Length>0
     ?"解凍は完了しました。再解凍は不要です。\r\n\r\n確定した解凍先\r\n"+Published
     :"解凍は完了していません。";
    return summary+"\r\n\r\n削除を確認できない作業フォルダ\r\n"+Staging+
     "\r\n\r\n復号済みの内容が残っている可能性があります。\r\n元書庫を保持し、後続の処理を停止しました。";
   }
  }
  public int Code;
  public bool SaveFailed,RecycleFailed,Recycled,Unverified,Retained;
 }
 public static string KeyName(string entry,int number){
  var parts=entry.Split('|');
  if(parts.Length==2)try{
   return Encoding.Unicode.GetString(ProtectedData.Unprotect(Convert.FromBase64String(parts[1]),null,DataProtectionScope.CurrentUser));
  }catch(Exception){}
  return "保存パスワード "+number;
 }
 public static void Forget(List<string> list,int index){if(index>=0&&index<list.Count)list.RemoveAt(index);}
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,ExactSpelling=true,SetLastError=true)]
 static extern uint GetFinalPathNameByHandleW(Microsoft.Win32.SafeHandles.SafeFileHandle file,StringBuilder path,uint size,uint flags);
 // The lease was acquired while the source denied renames. Follow that
 // same object, never enumerate the bin or infer a move from absence.
 static bool BinReceipt(FileStream lease,string src,uint[] id){
  var path=new StringBuilder(1024);
  uint n=GetFinalPathNameByHandleW(lease.SafeFileHandle,path,(uint)path.Capacity,0);
  if(n==0||n>=path.Capacity||!path.ToString().StartsWith(@"\\?\",StringComparison.Ordinal))return false;
  string dest=path.ToString(4,(int)n-4);
  using(var identity=System.Security.Principal.WindowsIdentity.GetCurrent()){
   if(identity.User==null)return false;
   string bin=Path.Combine(Path.GetPathRoot(src),@"$Recycle.Bin",identity.User.Value);
   if(!String.Equals(Path.GetDirectoryName(dest),bin,StringComparison.OrdinalIgnoreCase)||
      !Path.GetFileName(dest).StartsWith("$R",StringComparison.OrdinalIgnoreCase))return false;
  }
  // Windows 10/11 local bins pair the payload with a restore record.
  // Reject unknown layouts without reading other entries or enumerating.
  string metadata=Path.Combine(Path.GetDirectoryName(dest),"$I"+Path.GetFileName(dest).Substring(2));
  return Local(metadata)&&File.Exists(metadata)&&can_recycle(dest,dest.Length,id)==1;
 }
 static bool SourceGone(string path){
  try{File.GetAttributes(path);return false;}catch(FileNotFoundException){return true;}catch{return false;}
 }
 public static bool Local(string path){
  return !String.IsNullOrEmpty(path)&&path.Length>=3&&path[1]==':'&&path[2]=='\\'&&safe_path(path,path.Length)==1;
 }
 public static Task<Outcome> ProcessArchive(string src,string dst,Stop stop,Func<bool,Answer> ask,Func<string,int,uint[],int> move){
  return ProcessCore(src,dst,stop,ask,move,true,Bin);
 }
 // Same pipeline. The console never prompts, edits settings or inherits positive consent.
 public static bool UnattendedConsent(){return baseline.SingleConsent;}
 public static Task<Outcome> Unattended(string src,string dst,Stop stop,Func<string,int,uint[],int> move,bool saved,bool recycleRequested){
  return ProcessCore(src,dst,stop,null,move,saved,recycleRequested&&Bin);
 }
 static async Task<Outcome> ProcessCore(string src,string dst,Stop stop,Func<bool,Answer> ask,Func<string,int,uint[],int> move,bool saved,bool allowMove){
  var result=new Outcome{Code=3};
  if(!Local(src)||!Local(dst))return result;
  var id=new uint[13];
  OptionsData current;
  try{current=Locked(ReadOptions);}catch{if(menuEpoch==null)throw;result.Code=8;return result;}
  if(menuEpoch!=null&&!MenuCurrent(current)){result.Code=8;return result;}
  bool consent=allowMove&&current.Recycle&&(ask!=null||current.SingleConsent),canMove;
  Secrets=saved?current.Keys.ToList():new List<string>();baseline.Keys=current.Keys;
  using(var lease=new Lease()){
  using(var pin=new FileStream(src,FileMode.Open,FileAccess.Read,FileShare.Read)){
   canMove=consent&&GetFileInformationByHandle(pin.SafeFileHandle,id);
   // Overlap the read guard with a delete-sharing lease to deny in-place
   // writes through Shell handoff. The latter permits renames, so recheck ID.
   if(canMove)try{lease.Source=new FileStream(src,FileMode.Open,FileAccess.Read,FileShare.Read|FileShare.Delete);}catch{canMove=false;}
   result.Code=await Task.Run(()=>ExtractChecked(src,dst,stop,8UL<<30,out result.Published,out result.Staging,null,canMove?lease:null));
   bool retry=false;
   while(result.Code==2){
    if(stop()!=0){result.Code=6;break;}
    if(ask==null)break;
    var answer=ask(retry);
    if(answer==null||string.IsNullOrEmpty(answer.Password)){result.Code=6;break;}
    try{
     result.Code=await Task.Run(()=>ExtractChecked(src,dst,stop,8UL<<30,out result.Published,out result.Staging,answer.Password,canMove?lease:null));
     if(result.Code==0&&answer.Remember&&stop()==0){
      try{Remember(answer);}catch{result.SaveFailed=true;}
     }
    }finally{answer.Password=null;}
    retry=true;
   }
  }
  // The target may have changed while bytes were being verified. Never undo a published output.
  if(result.Code==0&&menuEpoch!=null){
   try{result.Unverified=!MenuCurrent(Locked(ReadOptions));}catch{result.Unverified=true;}
  }
  if(result.Code==0&&consent&&!result.Unverified&&!result.SaveFailed&&stop()==0){
   try{
    Locked(delegate{
     var final=ReadOptions();
     if(menuEpoch!=null&&!MenuCurrent(final)){result.Unverified=true;return false;}
     if(!final.Recycle||(ask==null&&!final.SingleConsent)||stop()!=0)return false;
     result.Unverified=!canMove||lease.Pins==IntPtr.Zero||!Local(result.Published)||can_recycle(src,src.Length,id)!=1;
     if(!result.Unverified){
      bool accepted=move(src,src.Length,id)==1;
      result.Recycled=accepted&&(ask!=null||BinReceipt(lease.Source,src,id))&&SourceGone(src);
      if(ask==null&&!result.Recycled)result.Retained=can_recycle(src,src.Length,id)==1;
     }
     result.RecycleFailed=!result.Recycled;return true;
    });
   }catch{result.RecycleFailed=true;}
  }
  return result;
  }
 }
 Answer Ask(string path,bool retry){
  using(var f=new ReadyDialog()){
   Style(f,"パスワード",280);
   f.StartPosition=shellOnly?FormStartPosition.CenterScreen:FormStartPosition.CenterParent;
   Mark(f,"\uE72E",Path.GetFileName(path),20,12,489,28,Strong,Ink);
   Put(f,new Label(),retry?"開けませんでした。パスワードの誤りか、書庫の破損が考えられます。":"この書庫のパスワードを入力してください。",20,46,500,28);
   var box=Put(f,new TextBox{UseSystemPasswordChar=true,MaxLength=512},"",20,80,486,32);
   var remember=Put(f,new CheckBox{Enabled=Secrets.Count<32},Secrets.Count<32?"解凍成功後に保存し、次回から自動で使う":"保存上限です。設定から不要な登録を削除してください。",20,120,495,31);
   Put(f,new Label(),"名前（任意）",20,166,110,26);
   var name=Put(f,new TextBox{Enabled=false,MaxLength=64},"",135,162,370,29);
   remember.CheckedChanged+=delegate{name.Enabled=remember.Checked;};
   f.CancelButton=ActionButton(f,"キャンセル",237,222,128,delegate{f.DialogResult=DialogResult.Cancel;});
   f.AcceptButton=ActionButton(f,"解凍する",378,222,128,delegate{if(box.TextLength>0)f.DialogResult=DialogResult.OK;});
   f.ActiveControl=box;
   if((shellOnly?f.ShowDialog():f.ShowDialog(this))!=DialogResult.OK)return null;
   var a=new Answer{Password=box.Text,Remember=remember.Checked,Name=name.Text};box.Clear();return a;
  }
 }
 public static int Extract(string src,string dst,Stop stop,ulong limit,out string output,string typed=null){
  string published,staging;
  int code=Extract(src,dst,stop,limit,out published,out staging,typed);
  output=code==7?staging:published;
  return code;
 }
 public static int Extract(string src,string dst,Stop stop,ulong limit,out string published,out string staging,string typed=null){
  return ExtractChecked(src,dst,stop,limit,out published,out staging,typed,null);
 }
 static int ExtractChecked(string src,string dst,Stop stop,ulong limit,out string published,out string staging,string typed,Lease lease){
  published=staging="";
  foreach(var key in typed==null?new string[]{null}.Concat(Secrets.Take(32)):new string[]{null}){
   byte[] bytes=null;IntPtr pw=IntPtr.Zero;
   try{
    // A deletion made during an earlier attempt also applies to this attempt.
    if(menuEpoch!=null||key!=null){
     OptionsData latest;
     try{latest=Locked(ReadOptions);}catch{if(menuEpoch==null)throw;return 8;}
     if(menuEpoch!=null&&!MenuCurrent(latest))return 8;
     if(key!=null&&!latest.Keys.Contains(key))continue;
    }
    if(key!=null||typed!=null){
     try{bytes=typed!=null?Encoding.Unicode.GetBytes(typed):ProtectedData.Unprotect(Convert.FromBase64String(key.Split('|')[0]),null,DataProtectionScope.CurrentUser);}
     catch(CryptographicException){continue;}catch(FormatException){continue;}
     pw=Marshal.AllocHGlobal(bytes.Length+2);
     Marshal.Copy(bytes,0,pw,bytes.Length);Marshal.WriteInt16(pw,bytes.Length,0);
    }
    var buf=new char[260];var residual=new char[260];
    ulong used;
    IntPtr pins;
    int r=hiraku40(src,src.Length,dst,dst.Length,pw,stop,limit,buf,residual,out used,lease==null?0:1,out pins);
    if(lease!=null)lease.Pins=pins;
    if(r==0||r==7){
     published=new string(buf).TrimEnd('\0');
     staging=new string(residual).TrimEnd('\0');
     return r;
    }
    if(used>limit)return 3;
    limit-=used;
    if(r==2)continue;
    return r;
   }finally{
    if(bytes!=null){Array.Clear(bytes,0,bytes.Length);if(pw!=IntPtr.Zero){Marshal.Copy(bytes,0,pw,bytes.Length);Marshal.FreeHGlobal(pw);}}
   }
  }return 2;
 }
 static T Put<T>(Control parent,T c,string text,int x,int y,int w,int h)where T:Control{
  if(c is ComboBox)((ComboBox)(Control)c).FlatStyle=FlatStyle.Flat;
  if(c is TextBoxBase||c is ListControl){c.BackColor=PanelInk;c.ForeColor=Ink;}
  c.Text=text;c.SetBounds(x,y,w,h);parent.Controls.Add(c);return c;
 }
 static Button ActionButton(Control f,string text,int x,int y,int w,Action action){
  var btn=Put(f,new SoftButton{Primary=text=="追加"||text=="変更"||text=="保存"||text=="解凍する"||text=="書庫を選択…"},text,x,y,w,34);
  btn.FlatAppearance.BorderColor=Color.LightSteelBlue;
  btn.Click+=delegate{try{action();}catch{MessageBox.Show(f,"操作できませんでした。保存先と権限を確認してください。");}};return btn;
 }
 static readonly Icon AppIcon=Icon.ExtractAssociatedIcon(typeof(Hiraku).Assembly.Location);
 // Never expose an empty client area while Windows creates the dialog.
 sealed class ReadyDialog : Form {
  [DllImport("dwmapi.dll")]
  static extern int DwmSetWindowAttribute(IntPtr hwnd,int attr,ref int value,int size);
  public ReadyDialog(){DoubleBuffered=true;Opacity=0;}
  protected override void OnHandleCreated(EventArgs e){
   base.OnHandleCreated(e);
   int yes=1;
   // Per-window only. Older Windows may ignore dark captions.
   DwmSetWindowAttribute(Handle,3,ref yes,4);
   DwmSetWindowAttribute(Handle,20,ref yes,4);
  }
  protected override void SetVisibleCore(bool value){
   if(!value||Visible){base.SetVisibleCore(value);return;}
   Opacity=0;
   try{
    base.SetVisibleCore(true);
    if(Visible)Refresh(); // Paint parent and children synchronously at zero opacity.
   }finally{
    if(!IsDisposed){Opacity=1;if(Visible)Update();}
   }
  }
 }
 static void Style(Form f,string title,int h){
  f.SuspendLayout();f.AutoScaleMode=AutoScaleMode.Dpi;f.AutoScaleDimensions=new SizeF(96,96);f.Load+=delegate{f.ResumeLayout(true);};
  f.Icon=AppIcon;f.Text=title;f.Font=new Font("Yu Gothic UI",10);f.BackColor=Night;
  f.ForeColor=Ink;f.ClientSize=new Size(530,h);
  f.FormBorderStyle=FormBorderStyle.FixedSingle;f.MaximizeBox=false;f.StartPosition=FormStartPosition.CenterScreen;
 }
 ComboBox target;Button settings,cancel;ListBox log;Label status;
 bool quick;volatile bool stop;public bool Busy;public int Success;
 public static string Destination(string entry){return entry.Split('|')[0];}
 public static string AliasOf(string entry){
  int i=entry.IndexOf('|');return i<0?"":entry.Substring(i+1);
 }
 public static bool Available(string p){
  try{return Local(p)&&Directory.Exists(p);}catch{return false;}
 }
 public static string Caption(string entry){
  string p=Destination(entry),name=AliasOf(entry);
  return (Available(p)?"":"[要確認] ")+(name==""?p:name+"   ·   "+p);
 }
 public static bool SetFolder(List<string> items,int index,string p,string name){
  if(String.IsNullOrWhiteSpace(p)||p.Contains("|")||name.IndexOfAny(new[]{'|','\r','\n'})>=0)return false;
  if(!Available(p))return false;
  p=new DirectoryInfo(p).FullName;name=name.Trim();
  for(int i=0;i<items.Count;i++)if(i!=index&&String.Equals(Destination(items[i]).TrimEnd('\\'),p.TrimEnd('\\'),StringComparison.OrdinalIgnoreCase))return false;
  string item=p+(name.Length==0?"":"|"+name);
  if(index<0)items.Add(item);else items[index]=item;
  return true;
 }
 public static int Reorder(List<string> items,int i,int offset){
  int j=i+offset;if(i<0||i>=items.Count||j<0||j>=items.Count)return i;
  string v=items[i];items.RemoveAt(i);items.Insert(j,v);return j;
 }
 void Targets(){
  target.Items.Clear();
  foreach(var entry in Folders){
   string name=AliasOf(entry);
   if(name.Length==0||Folders.Count(x=>String.Equals(AliasOf(x),name,StringComparison.OrdinalIgnoreCase))>1)name=Caption(entry);
   else if(!Available(Destination(entry)))name="[要確認] "+name;
   target.Items.Add(name);
  }
  if(Folders.Count>0)target.SelectedIndex=0;
 }
 static bool EditFolder(Form parent,List<string> items,int index){
  using(var d=new ReadyDialog()){
   Style(d,index<0?"解凍先を追加":"解凍先を編集",264);d.StartPosition=FormStartPosition.CenterParent;
   var entry=index<0?"":items[index];
   Put(d,new Label{Font=Strong,ForeColor=Blue},"フォルダの場所",21,16,480,23);
   var path=Put(d,new TextBox(),Destination(entry),20,47,372,29);
   ActionButton(d,"参照…",402,43,106,delegate{using(var picker=new FolderBrowserDialog()){
    if(Available(path.Text))picker.SelectedPath=path.Text;
    if(picker.ShowDialog(d)==DialogResult.OK)path.Text=picker.SelectedPath;
   }});
   Put(d,new Label{Font=Strong,ForeColor=Blue},"表示名（省略可）",21,94,470,27);
   var name=Put(d,new TextBox{MaxLength=48},AliasOf(entry),20,125,488,30);
   var hint=Put(d,new Label{ForeColor=Muted},"例   素材、仕事用など。未入力ならパスで表示します。",20,161,492,40);
   d.CancelButton=ActionButton(d,"キャンセル",243,211,128,delegate{d.DialogResult=DialogResult.Cancel;});
   d.AcceptButton=ActionButton(d,index<0?"追加":"変更",382,211,126,delegate{
    if(SetFolder(items,index,path.Text.Trim().Trim('"'),name.Text))d.DialogResult=DialogResult.OK;
    else{hint.ForeColor=Color.FromArgb(255,147,153);hint.Text="既存のローカルフォルダを指定してください。重複や「|」は使えません。";}
   });
   return d.ShowDialog(parent)==DialogResult.OK;
  }
 }
 void Options(){
  using(var f=new ReadyDialog()){
   Style(f,"設定",544);f.StartPosition=shellOnly?FormStartPosition.CenterScreen:FormStartPosition.CenterParent;
   ReloadTargets(true);
   var items=Folders.ToList();
   int selected=target.SelectedIndex;
   Mark(f,"\uF12B","登録フォルダ",20,13,158,27,Strong,Blue);
   var notice=Put(f,new Label{Font=SmallText,ForeColor=Muted,TextAlign=ContentAlignment.MiddleRight,AutoEllipsis=true},"一覧にフォルダをドロップ  ↓",180,13,326,27);
   var list=Put(f,new ListBox{HorizontalScrollbar=true,BorderStyle=BorderStyle.FixedSingle,IntegralHeight=false},"",20,48,486,92);
   Action<int> sync=index=>{
    list.Items.Clear();list.Items.AddRange(items.Select(Caption).ToArray());
    if(items.Count>0)list.SelectedIndex=Math.Max(0,Math.Min(index,items.Count-1));
   };
   sync(selected);
   FolderTarget(list,notice,items,delegate{sync(items.Count-1);});
   Action edit=delegate{int i=list.SelectedIndex;if(i>=0&&EditFolder(f,items,i))sync(i);};
   list.DoubleClick+=delegate{edit();};
   ActionButton(f,"追加…",20,148,90,delegate{if(EditFolder(f,items,-1)){selected=items.Count-1;sync(selected);}});
   ActionButton(f,"編集…",115,148,88,edit);
   ActionButton(f,"上へ",208,148,77,delegate{int i=list.SelectedIndex,j=Reorder(items,i,-1);selected=TrackSelection(selected,i,j);sync(j);});
   ActionButton(f,"下へ",290,148,77,delegate{int i=list.SelectedIndex,j=Reorder(items,i,1);selected=TrackSelection(selected,i,j);sync(j);});
   ActionButton(f,"一覧から外す",372,148,134,delegate{int i=list.SelectedIndex;if(i>=0){selected=TrackSelection(selected,i,-1);items.RemoveAt(i);sync(i);}});
   Mark(f,"\uE74D","元書庫の扱い",20,195,486,25,Strong,Blue);
   var bin=Put(f,new CheckBox{Checked=Bin},"成功した元書庫をごみ箱に移動する",20,224,488,29);
   Put(f,new Label{ForeColor=Muted},"フォルダの自動表示はメイン画面で切り替えます。",21,255,488,24);
   var keys=Secrets.ToList();
   Mark(f,"\uE72E","保存パスワード   •   解凍時に追加",20,290,485,25,Strong,Blue);
   var saved=Put(f,new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList},"",20,328,345,32);
   for(int i=0;i<keys.Count;i++)saved.Items.Add(KeyName(keys[i],i+1));
   if(keys.Count>0)saved.SelectedIndex=0;
   ActionButton(f,"個別に削除",379,324,128,delegate{
    int i=saved.SelectedIndex;if(i<0)return;Forget(keys,i);saved.Items.RemoveAt(i);
    if(keys.Count>0)saved.SelectedIndex=Math.Min(i,keys.Count-1);
   });
   var state=Mark(f,"\uE8B0","右クリックメニュー   •   "+ShellState(),20,375,485,25,Strong,Blue);
   foreach(bool install in new[]{true,false})ActionButton(f,install?"登録…":"登録解除…",install?20:158,410,127,delegate{
    if(MessageBox.Show(f,"このユーザーの ZIP・7z・RAR 用メニューを"+(install?"登録":"解除")+"しますか？","確認",MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
    try{Shell(install);}catch{MessageBox.Show(f,"登録状態または権限を確認してください。競合する項目は変更できません。");}finally{state.Text="右クリックメニュー   •   "+ShellState();}
   });
   Put(f,new Label{ForeColor=Muted},"この操作はすぐ反映されます",290,416,220,26);
   f.CancelButton=ActionButton(f,"閉じる",265,486,110,f.Close);
   ActionButton(f,"保存",387,486,120,delegate{
    if(bin.Checked&&!Bin&&MessageBox.Show(f,"成功した元書庫をごみ箱へ自動で移動します。よろしいですか？","確認",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
    try{SaveEditor(items,keys,bin.Checked);}
    catch(Conflict){MessageBox.Show(f,"別の画面で設定が変更されました。閉じてから設定を開き直してください。");return;}
    catch{MessageBox.Show(f,"保存できませんでした。変更は未保存です。権限や使用中のファイルを確認し、再度保存してください。");return;}
    Targets();target.SelectedIndex=selected;UpdatePlan();f.Close();
   });
   f.ShowDialog(this);
  }
 }
 public static bool PlanLaunch(string[] args,int count,Func<int> pick,out int selected,out bool quickMode){
  selected=0;quickMode=false;
  if(args.Length==0)return false;
  bool saved=args[0]=="--saved";
  if(!saved&&args[0]!="--here")return true;
  if(args.Length<2)return false;
  if(saved){
   if(count==0)return false;
   int i=count==1?0:pick();
   if(i<0||i>=count)return false;
   selected=i+1;
  }
  quickMode=true;return true;
 }
 static string Digest128(string text){
  using(var sha=SHA256.Create()){
   var bytes=sha.ComputeHash(Encoding.UTF8.GetBytes(text));
   return BitConverter.ToString(bytes,0,16).Replace("-","").ToLowerInvariant();
  }
 }
 public static string DestinationId(string path){return Digest128("Dadbazip/1\n"+path);}
 // Match Menu.cpp. A freshness check, not an authorization token.
 static string MenuTag(OptionsData d){
  return Digest128("Dadbazip/menu/1\n"+(d.Recycle?"1\n":"0\n")+(d.Open?"1\n":"0\n")+String.Join("\n",d.Paths)+"\n");
 }
 static string menuEpoch;
 static bool MenuCurrent(OptionsData d){
  return (!d.Recycle||d.SingleConsent)&&MenuTag(d)==menuEpoch;
 }
 static bool TargetMode(string[] args){
  return args.Length>0&&(args[0]=="--target-id"||args[0]=="--more-targets");
 }
 static void MenuChanged(){
  MessageBox.Show("登録先または設定が変更されたか、登録先を確認できません。右クリックから選び直してください。","Dadbazip  /  登録先の確認");
 }
 async Task RunTarget(string[] args){
  bool more=args[0]=="--more-targets";
  int first=more?2:3;
  if(args.Length<=first){MenuChanged();return;}
  menuEpoch=args[first-1];
  if(!MenuCurrent(baseline)||(more&&Folders.Count<=5)){MenuChanged();return;}
  string id=args[1];
  if(more){
   int chosen=PickTargetFrom(5);
   if(chosen<0)return;
   id=DestinationId(Destination(Folders[chosen]));
  }
  var now=Locked(ReadOptions);
  if(!MenuCurrent(now)){MenuChanged();return;}
  var paths=now.Paths.Select(Destination).ToList();
  int index=paths.FindIndex(p=>DestinationId(p)==id);
  if(index<0||(index>=5)!=more||paths.FindLastIndex(p=>DestinationId(p)==id)!=index||
     String.IsNullOrWhiteSpace(paths[index])||
     paths.Count(p=>String.Equals(p.TrimEnd('\\'),paths[index].TrimEnd('\\'),StringComparison.OrdinalIgnoreCase))!=1){
   MenuChanged();return;
  }
  shellDestination=paths[index];quick=true;
  await RunBatch(args.Skip(first).ToArray());
 }
 
 int PickTarget(){return PickTargetFrom(0);}
 int PickTargetFrom(int first){
  using(var dialog=new ReadyDialog()){
   Style(dialog,"登録先を選択",128);
   var choices=Put(dialog,new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList},"",20,20,485,32);
   choices.DropDownWidth=Math.Max(choices.Width,Math.Min(900,Screen.FromControl(dialog).WorkingArea.Width-40));
   choices.Items.AddRange(Folders.Skip(first).Select((entry,i)=>(first+i+1)+"  "+Caption(entry)).ToArray());choices.SelectedIndex=0;
   dialog.CancelButton=ActionButton(dialog,"キャンセル",239,70,128,delegate{dialog.DialogResult=DialogResult.Cancel;});
   dialog.AcceptButton=ActionButton(dialog,"解凍する",380,70,125,delegate{dialog.DialogResult=DialogResult.OK;});
   return (shellOnly?dialog.ShowDialog():dialog.ShowDialog(this))==DialogResult.OK&&choices.SelectedIndex>=0?first+choices.SelectedIndex:-1;
  }
 }
 public void StartFiles(string[] args){
  int selected;
  if(!PlanLaunch(args,Folders.Count,PickTarget,out selected,out quick)){
   if(args.Length>1&&args[0]=="--saved"&&Folders.Count==0)status.Text="設定から解凍先を登録してください";
   return;
  }
  if(selected>0){saved.Checked=true;target.SelectedIndex=selected-1;}else here.Checked=true;
  Run(args.Skip(quick?1:0).ToArray());
 }
 [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
 bool shellOnly;
 string shellDestination;
 void ShellLoop(string[] args){
  // Start on the UI thread without creating a native window for the main form.
  using(var loop=new ApplicationContext()){
   EventHandler start=null;
   start=async delegate{
    Application.Idle-=start;
    try{
     if(TargetMode(args)){await RunTarget(args);return;}
     int index;bool direct;
     if(!PlanLaunch(args,Folders.Count,PickTarget,out index,out direct)){
      if(args[0]=="--saved"&&Folders.Count==0)
       MessageBox.Show("Dadbazip の設定から解凍先を登録してください。","登録先がありません");
      return;
     }
     if(index>0)shellDestination=Destination(Folders[index-1]);
     await RunBatch(args.Skip(1).ToArray());
    }catch{MessageBox.Show("解凍結果を確認できませんでした。元書庫と展開先をご確認ください。","Dadbazip");}
    finally{loop.ExitThread();}
   };
   Application.Idle+=start;
   try{Application.Run(loop);}finally{Application.Idle-=start;}
  }
 }
 void ShellReport(){
  using(var report=new ReadyDialog()){
   Style(report,"Dadbazip  /  解凍結果",275);
   Put(report,new Label{ForeColor=Blue,Font=Strong,AutoEllipsis=true},status.Text,20,15,490,30);
   var text=String.Join("\r\n\r\n",rows.Select(row=>row.ToString().TrimEnd()));
   Put(report,new TextBox{ReadOnly=true,Multiline=true,ScrollBars=ScrollBars.Vertical},text,20,49,490,158);
   report.AcceptButton=report.CancelButton=ActionButton(report,"閉じる",383,224,127,report.Close);
   report.ShowDialog();
  }
 }
 public static void CheckDecoder(Stream file){
  using(var sha=new SHA256CryptoServiceProvider()){
   if(BitConverter.ToString(sha.ComputeHash(file)).Replace("-","")!="AA5C209FE2EB088DC13532FA81B0C8E5D3837343A67688C9E5FF00B640E130D2")throw new IOException();
  }
 }
 [STAThread] static void Main(string[] args){
  SetProcessDPIAware();Application.EnableVisualStyles();
  try{
   using(var file=File.OpenRead(Path.Combine(Home,"7z.dll"))){
    CheckDecoder(file);
    if(!CoreReady()){MessageBox.Show("HirakuCore.dll を読み込めないか、版が異なります。0.7.0 x64 のファイル一式を確認してください。","Dadbazip");return;}
    LoadOptions();
    bool shell=TargetMode(args)||args.Length>1&&(args[0]=="--here"||args[0]=="--saved");
    using(var f=new Hiraku(shell)){
     if(shell)f.ShellLoop(args);
     else{f.Shown+=delegate{f.StartFiles(args);};Application.Run(f);}
    }
   }
  }catch{MessageBox.Show("7z.dll または設定を確認してください。","Dadbazip");}
 }
}

