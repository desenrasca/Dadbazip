using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.IO;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;

partial class Hiraku {
 static Color RGB(int hex){return Color.FromArgb(255,Color.FromArgb(hex));}
 static readonly Color Night=RGB(0x101B2D), PanelInk=RGB(0x172740), Ink=RGB(0xF1F5FF), Blue=RGB(0x4DB5FF), Muted=RGB(0xABB9CF), Rule=RGB(0x344E70), Mist=RGB(0x122D4C), Ocean=RGB(0x79CDFF), Dark=RGB(0x07111E);
 static readonly Font SmallText=new Font("Yu Gothic UI",9), Strong=new Font("Yu Gothic UI",10,FontStyle.Bold), Head=new Font("Yu Gothic UI",14,FontStyle.Bold);
 static GraphicsPath Round(Rectangle r,int radius){
  var p=new GraphicsPath();int n=radius*2;
  p.AddArc(r.X,r.Y,n,n,180,90);p.AddArc(r.Right-n,r.Y,n,n,270,90);
  p.AddArc(r.Right-n,r.Bottom-n,n,n,0,90);p.AddArc(r.X,r.Bottom-n,n,n,90,90);p.CloseFigure();return p;
 }
 static void Tile(Graphics g,Rectangle rect,int radius,Color fill,Color stroke){
  g.SmoothingMode=SmoothingMode.AntiAlias;
  using(var shape=Round(rect,radius))using(var b=new SolidBrush(fill))using(var p=new Pen(stroke)){g.FillPath(b,shape);g.DrawPath(p,shape);}
 }
 static void TextAt(Graphics g,string s,Font font,Rectangle r,Color color,bool centered=false){
  TextRenderer.DrawText(g,s,font,r,color,TextFormatFlags.SingleLine|TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis|TextFormatFlags.NoPrefix|(centered?TextFormatFlags.HorizontalCenter:0));
 }
 static readonly Font Symbols=new Font("Segoe MDL2 Assets",12);
 static Label Mark(Control parent,string icon,string text,int x,int y,int w,int h,Font font,Color color){
  var sign=Put(parent,new Label{Font=Symbols,TextAlign=ContentAlignment.MiddleCenter,ForeColor=Blue,AccessibleRole=AccessibleRole.Graphic,AccessibleName=text},icon,x,y,24,h);
  return Put(parent,new Label{Tag=sign,Font=font,ForeColor=color,TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true,UseMnemonic=false},text,x+29,y,w-29,h);
 }
 static void Badge(Graphics g,string icon,string text,Font font,Rectangle r,Color color){
  if(icon==""){TextAt(g,text,font,r,color,true);return;}
  int n=Symbols.Height+6;
  int x=r.Left+Math.Max(0,(r.Width-n-TextRenderer.MeasureText(text,font).Width)/2);
  TextRenderer.DrawText(g,icon,Symbols,new Rectangle(x,r.Y,n,r.Height),color,TextFormatFlags.NoPadding|TextFormatFlags.VerticalCenter|TextFormatFlags.HorizontalCenter);
  TextAt(g,text,font,new Rectangle(x+n,r.Y,r.Right-x-n,r.Height),color);
 }
 static string Sign(string text){
  switch(text){
   case "設定":return "\uE713";case "ヘルプ":return "\uE897";case "書庫を選択…":return "\uE710";
   case "追加…":return "\uE710";case "編集…":return "\uE70F";case "上へ":return "\uE74A";case "下へ":return "\uE74B";
   case "中止":return "\uE71A";case "完了":return "\uE73E";case "失敗":return "\uE783";
   case "待機":return "\uE823";case "処理中":return "\uE895";case "要確認":return "\uE7BA";
   case "解凍する":return "\uE785";case "参照…":return "\uF12B";default:return "";
  }
 }
 class SoftButton:Button {
  public bool Primary;
  bool hover;
  public SoftButton(){FlatStyle=FlatStyle.Flat;FlatAppearance.BorderSize=0;DoubleBuffered=true;Cursor=Cursors.Hand;Font=Strong;}
  protected override void OnMouseEnter(EventArgs e){base.OnMouseEnter(e);hover=true;Invalidate();}
  protected override void OnMouseLeave(EventArgs e){base.OnMouseLeave(e);hover=false;Invalidate();}
  protected override void OnPaint(PaintEventArgs e){
   e.Graphics.Clear(Parent is DropZone?Mist:Parent.BackColor);
   if(Parent is Hiraku&&(Text=="設定"||Text=="ヘルプ")){
    if(hover||Focused)Tile(e.Graphics,new Rectangle(1,1,Width-3,Height-3),8,Mist,Focused?Blue:Rule);
    Badge(e.Graphics,Sign(Text),Text,Font,ClientRectangle,Enabled?Ink:Muted);return;
   }
   var c=!Enabled?Rule:Primary?(hover?Ocean:Blue):hover?Mist:PanelInk;
   Tile(e.Graphics,new Rectangle(1,1,Width-3,Height-3),8,c,Focused?Ink:Primary?c:Rule);
   Badge(e.Graphics,Sign(Text),Text,Font,ClientRectangle,!Enabled?Muted:Primary?Dark:Ink);
   if(Focused&&ShowFocusCues)ControlPaint.DrawFocusRectangle(e.Graphics,new Rectangle(5,5,Width-10,Height-10));
  }
 }
 class Brand:Control {
  public Brand(){DoubleBuffered=true;AccessibleName="Dadbazip";}
  protected override void OnPaint(PaintEventArgs e){
   var g=e.Graphics;var s=g.Save();g.ScaleTransform(Width/38f,Height/38f);
   g.InterpolationMode=InterpolationMode.HighQualityBicubic;
   g.DrawIcon(AppIcon,new Rectangle(0,0,38,38));
   g.Restore(s);
  }
 }
 class Card:Panel {
  public Card(){BackColor=PanelInk;DoubleBuffered=true;}
  protected override void OnPaint(PaintEventArgs e){
   e.Graphics.Clear(Parent.BackColor);Tile(e.Graphics,new Rectangle(1,1,Width-3,Height-3),13,BackColor,Rule);
  }
 }
 class Place:RadioButton {
  readonly string glyph;bool hover;
  public Place(string icon){
   glyph=icon;Appearance=Appearance.Button;FlatStyle=FlatStyle.Flat;FlatAppearance.BorderSize=0;
   Font=Strong;DoubleBuffered=true;Cursor=Cursors.Hand;UseMnemonic=false;
  }
  protected override void OnMouseEnter(EventArgs e){base.OnMouseEnter(e);hover=true;Invalidate();}
  protected override void OnMouseLeave(EventArgs e){base.OnMouseLeave(e);hover=false;Invalidate();}
  protected override void OnPaint(PaintEventArgs e){
   var g=e.Graphics;g.Clear(PanelInk);
   Tile(g,new Rectangle(1,1,Width-3,Height-3),6,Checked?Blue:hover?Mist:PanelInk,Checked||hover?Blue:Rule);
   Badge(g,Checked?"\uE73E":glyph,Text,Font,ClientRectangle,Checked?Dark:Enabled?Ink:Muted);
   if(Focused&&ShowFocusCues)ControlPaint.DrawFocusRectangle(g,new Rectangle(5,5,Width-10,Height-10));
  }
 }
 class DropZone:Panel {
  public bool Over;
  public string Plan="";
  public DropZone(){DoubleBuffered=true;AccessibleName="書庫をドロップ、またはクリックして選択";Cursor=Cursors.Hand;}
  protected override void OnPaint(PaintEventArgs e){
   var g=e.Graphics;g.Clear(Parent.BackColor);float s=Width/530f;int mid=Width/2;
   Tile(g,new Rectangle(1,1,Width-3,Height-3),13,Over?RGB(0x204973):Mist,Over?Blue:RGB(0x346595));
   var surface=g.Save();g.ScaleTransform(s,s);
   // Two clipped-looking trails pointing towards the drop target.
   for(int side=0;side<2;side++){
    var axis=g.Save();
    if(side==1){g.TranslateTransform(530,166);g.RotateTransform(180);}
    using(var wash=new LinearGradientBrush(new Point(2,0),new Point(169,0),Color.FromArgb(82,Blue),Color.FromArgb(0,Blue))){
     g.FillPolygon(wash,new[]{new Point(2,118),new Point(171,26),new Point(70,99),new Point(97,92),new Point(3,147)});
     g.FillPolygon(wash,new[]{new Point(2,97),new Point(116,48),new Point(2,107)});
    }
    using(var edge=new SolidBrush(Blue)){
     g.FillPolygon(edge,new[]{new Point(2,119),new Point(141,42),new Point(2,124)});
     for(int i=0;i<3;i++)g.FillPolygon(edge,new[]{new Point(24+i*11,21),new Point(31+i*11,21),new Point(26+i*11,29),new Point(19+i*11,29)});
    }
    g.Restore(axis);
   }
   g.Restore(surface);
   var old=g.Save();g.TranslateTransform(mid,15*s);g.ScaleTransform(s,s);
   using(var a=new SolidBrush(RGB(0x2472C8)))using(var b=new SolidBrush(Blue)){
    g.FillPolygon(a,new[]{new Point(-22,12),new Point(-6,12),new Point(0,18),new Point(22,18),new Point(22,37),new Point(-22,37)});
    g.FillPolygon(b,new[]{new Point(-26,23),new Point(26,23),new Point(22,43),new Point(-22,43)});
   }
   using(var line=new Pen(Ocean,3){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round}){
    g.DrawLine(line,8,2,8,15);g.DrawLines(line,new[]{new Point(2,9),new Point(8,15),new Point(14,9)});
    line.Color=Dark;for(int j=0;j<3;j++)g.DrawLine(line,-4+j%2*4,26+j*6,j%2*4,26+j*6);
   }
   g.Restore(old);
   TextAt(g,Over?"離すと解凍を開始":Enabled?"書庫をここにドロップ":"解凍しています",Head,new Rectangle(0,(int)(62*s),Width,(int)(33*s)),Ink,true);
   TextAt(g,Over?Plan:"ZIP   /   7z   /   RAR",SmallText,new Rectangle(16,(int)(95*s),Width-32,(int)(21*s)),Muted,true);
  }
 }
 Card card;
 Place here,manual,saved;
 Button browse,edit;
 TextBox folder;
 Label hint,emptyPath;
 readonly ToolTip tips=new ToolTip();
 void ResultHint(List<string> paths){
  string confirmed=OpenTarget(paths,true);
  if(confirmed==null){UpdatePlan();return;}
  hint.ForeColor=Color.FromArgb(94,230,193);hint.Text=(paths.Count==1?"解凍先   ›   ":"共通の展開先   ›   ")+confirmed;
  tips.SetToolTip(hint,hint.Text);
 }
 string Route(){
  if(shellOnly)return shellDestination;
  if(manual.Checked)return folder.Text.Trim().Trim('"');
  if(saved.Checked)return target.SelectedIndex>=0&&target.SelectedIndex<Folders.Count?Destination(Folders[target.SelectedIndex]):"";
  return null;
 }
 void UpdatePlan(){
  if(hint==null)return;
  bool registered=saved.Checked,custom=manual.Checked;
  folder.Visible=browse.Visible=custom;
  edit.Visible=registered;
  target.Visible=registered&&Folders.Count!=0;emptyPath.Visible=registered&&Folders.Count==0;
  var p=Route();
  string plan=p==null?"中身がひとつのフォルダなら、そのまま使います":p.Length==0?
   (custom?"フォルダを選ぶか、パスを入力してください":Folders.Count>0?"登録先を選んでください":"フォルダをドロップ、または「編集」から追加"):
   "展開先   ›   "+p;
  zone.Plan=p==null?"展開先   ›   書庫と同じ場所":plan;zone.Invalidate();
  hint.Text=plan;tips.SetToolTip(hint,plan);
  hint.ForeColor=p==null?Ocean:Muted;
 }
 // FileDrop is untrusted. Only folder surfaces can append destinations.
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(string name,uint access,uint share,IntPtr sa,uint disposition,uint flags,IntPtr template);
 static bool FolderAccess(string path){
  if(!Available(path))return false;
  // FILE_LIST_DIRECTORY | FILE_ADD_SUBDIRECTORY, OPEN_EXISTING, no test writes.
  using(var h=CreateFileW(path,5,7,IntPtr.Zero,3,0x02200000,IntPtr.Zero)){
   var info=new uint[13];
   return !h.IsInvalid&&GetFileInformationByHandle(h,info)&&(info[0]&0x410)==0x10;
  }
 }
 static string[] DropPaths(DragEventArgs e,bool directories,out string reason){
  reason=directories?"フォルダだけをドロップしてください":"フォルダの登録は「登録先」へ";
  e.Effect=DragDropEffects.None;
  try{
   if((e.AllowedEffect&DragDropEffects.Copy)==0||e.Data==null)return null;
   var paths=e.Data.GetData(DataFormats.FileDrop) as string[];
   if(paths==null||paths.Length==0)return null;
   bool folderSeen=false,fileSeen=false;
   foreach(string p in paths){
    if(!Local(p))throw new IOException();
    if(Directory.Exists(p))folderSeen=true;
    else if(File.Exists(p))fileSeen=true;
    else throw new IOException();
    if(fileSeen&&folderSeen){reason="書庫とフォルダは分けてください";return null;}
   }
   return directories==folderSeen?(string[])paths.Clone():null;
  }catch{reason="場所とアクセス権を確認してください";return null;}
 }
 void FolderTarget(Control surface,Label notice,List<string> draft,Action refresh){
  surface.AllowDrop=true;
  bool hover=false;
  string normal=notice.Text;
  surface.DragEnter+=(sender,e)=>{
   e.Effect=DragDropEffects.None;if(Busy)return;
   string reason;hover=DropPaths(e,true,out reason)!=null;
   notice.Text=hover?(draft==null?"離すと登録  ·  展開先はそのまま":"離すと一覧に追加  ·  保存で確定"):reason;
   notice.ForeColor=hover?Blue:Color.FromArgb(255,202,115);
   if(hover)e.Effect=DragDropEffects.Copy;
  };
  surface.DragOver+=(sender,e)=>e.Effect=hover&&!Busy?(e.AllowedEffect&DragDropEffects.Copy):DragDropEffects.None;
  surface.DragLeave+=delegate{hover=false;notice.Text=normal;notice.ForeColor=Muted;};
  surface.DragDrop+=(sender,e)=>{
   e.Effect=DragDropEffects.None;hover=false;if(Busy)return;
   string reason;var paths=DropPaths(e,true,out reason);
   notice.ForeColor=Color.FromArgb(255,202,115);
   if(paths==null){notice.Text=reason;return;}
   bool saving=false;
   try{
    var entries=(draft??Folders).ToList();
    int added=0;
    foreach(var path in paths){
     if(!FolderAccess(path))throw new IOException();
     var dir=new DirectoryInfo(path);
     string key=dir.FullName.TrimEnd('\\');
     if(entries.Any(x=>String.Equals(Destination(x).TrimEnd('\\'),key,StringComparison.OrdinalIgnoreCase)))continue;
     if(!SetFolder(entries,-1,path,dir.Name.Length<=48?dir.Name:""))throw new IOException();
     added++;
    }
    if(added==0){notice.Text="登録済みです";return;}
    if(draft==null){
     int index=target.SelectedIndex;
     saving=true;SaveEditor(entries,Secrets,Bin);
     Targets();target.SelectedIndex=index;UpdatePlan();
    }else{
     draft.Clear();draft.AddRange(entries);refresh();
    }
    notice.Text=added+(draft==null?" 件登録":" 件追加")+(added<paths.Length?"  ·  重複 "+(paths.Length-added):"")+(draft!=null?"  ·  保存で確定":"");
    notice.ForeColor=Ocean;e.Effect=DragDropEffects.Copy;
   }catch(Conflict){notice.Text="設定が変わりました。設定を開き直してください";}
   catch{notice.Text=saving?"保存できません。権限を確認してください":"登録不可  ·  場所とアクセス権を確認";}
  };
 }
 void ArchiveTarget(Label notice){
  string normal=notice.Text;
  DragEnter+=(sender,e)=>{
   e.Effect=DragDropEffects.None;if(Busy)return;
   string reason;zone.Over=DropPaths(e,false,out reason)!=null;zone.Invalidate();
   if(zone.Over)e.Effect=DragDropEffects.Copy;
   else{notice.Text=reason;notice.ForeColor=Blue;}
  };
  DragOver+=(sender,e)=>e.Effect=zone.Over&&!Busy?(e.AllowedEffect&DragDropEffects.Copy):DragDropEffects.None;
  DragLeave+=delegate{zone.Over=false;zone.Invalidate();notice.Text=normal;notice.ForeColor=Muted;};
  DragDrop+=(sender,e)=>{
   e.Effect=DragDropEffects.None;zone.Over=false;zone.Invalidate();if(Busy)return;
   string reason;var paths=DropPaths(e,false,out reason);
   notice.Text=paths==null?reason:normal;notice.ForeColor=Muted;
   if(paths!=null){e.Effect=DragDropEffects.Copy;Run(paths);}
  };
 }

 void DestinationCard(){
  card=Put(this,new Card(),"",26,248,530,151);
  Put(card,new Label{Font=Strong,ForeColor=Ink,TextAlign=ContentAlignment.MiddleLeft},"展開先",18,9,95,25);
  var notice=Put(card,new Label{Font=SmallText,ForeColor=Muted,TextAlign=ContentAlignment.MiddleRight,AutoEllipsis=true},"フォルダをドロップして登録  ↓",119,9,392,25);
  here=Put(card,new Place("\uF12B"),"書庫と同じ場所",16,39,164,37);
  manual=Put(card,new Place("\uE8E5"),"場所を指定",183,39,164,37);
  saved=Put(card,new Place("\uE734"),"登録先",350,39,164,37);
  here.Checked=true;
  folder=Put(card,new TextBox{AccessibleName="今回の展開先",MaxLength=240},"",20,87,403,30);
  browse=ActionButton(card,"参照…",428,82,86,delegate{
   using(var d=new FolderBrowserDialog{Description="今回の展開先を選択",ShowNewFolderButton=false}){
    if(Available(Route()))d.SelectedPath=Route();
    if(d.ShowDialog(this)==DialogResult.OK)folder.Text=d.SelectedPath;
   }
  });
  target=Put(card,new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList,AccessibleName="登録先",DropDownWidth=480},"",20,87,403,31);
  emptyPath=Put(card,new Label{TextAlign=ContentAlignment.MiddleLeft,ForeColor=Muted},"登録先がありません",20,83,395,32);
  edit=ActionButton(card,"編集…",428,82,86,delegate{settings.PerformClick();});
  hint=Put(card,new Label{ForeColor=Muted,Font=SmallText,AutoEllipsis=true,TextAlign=ContentAlignment.MiddleLeft,UseMnemonic=false},"",18,117,495,24);
  var same=Mark(card,"\uF12B","元の書庫の隣に展開",19,85,490,31,Strong,Ink);
  Action refresh=delegate{
   same.Visible=((Control)same.Tag).Visible=here.Checked;
   if(saved.Checked&&target.SelectedIndex<0&&Folders.Count>0)target.SelectedIndex=0;
   UpdatePlan();
  };
  foreach(var p in new[]{here,manual,saved})p.CheckedChanged+=delegate{if(p.Checked)refresh();};
  target.SelectedIndexChanged+=delegate{UpdatePlan();};
  folder.TextChanged+=delegate{UpdatePlan();};
  foreach(Control c in new Control[]{saved,notice,emptyPath,target}){
   FolderTarget(c,notice,null,null);
   tips.SetToolTip(c,"フォルダ専用  ·  ドロップで登録。現在の展開先は変わりません");
  }
  ArchiveTarget(notice);
  Targets();refresh();
 }
 void Guide(){
  MessageBox.Show(this,"展開先を選び、書庫をドロップするとすぐに解凍します。\r\n同名なら連番を追加します。複数の書庫も同時に選べます。「場所を指定」は今回の画面でのみ有効です。\r\n\r\nCtrl + O     書庫を選択\r\nEsc             処理を中止\r\nEnter          選択した結果の詳細\r\n\r\n結果行をダブルクリックすると、解凍先や失敗の理由を確認できます。\r\n\r\nフォルダは「登録先」にドロップして登録します。設定の一覧では「保存」で確定します。書庫とは分けてください。\r\n長い処理では進捗が表示されます。中止は Esc キーでもできます。\r\n設定から解凍先の登録、保存パスワードの管理、右クリックメニューの登録ができます。","使い方");
 }
 class Row {
  public string Name,State="待機",Detail="";
  public Color Hue=Muted;
  public override string ToString(){return State+"  "+Name+"  "+Detail;}
 }
 List<Row> rows=new List<Row>();
 Panel progress,fill;
 DropZone zone;Button choose;CheckBox open;
 void Change(int i,string state,Color hue,string detail){
  var r=rows[i];r.State=state;r.Hue=hue;r.Detail=detail;
  if(shellOnly)return;
  log.Items[i]=r;log.TopIndex=Math.Max(0,i-1);log.Invalidate();
 }
 void Details(){
  var r=log.SelectedItem as Row;if(r==null)return;
  MessageBox.Show(this,r.Name+Environment.NewLine+r.Detail,r.State);
 }
 void DrawRow(object sender,DrawItemEventArgs e){
  if(e.Index<0||e.Index>=rows.Count)return;
  var row=rows[e.Index];var b=e.Bounds;var g=e.Graphics;int unit=(int)(b.Height/29f*10);
  using(var bg=new SolidBrush((e.State&DrawItemState.Selected)!=0?RGB(0x244568):PanelInk))g.FillRectangle(bg,b);
  Tile(g,new Rectangle(5,b.Top+4,unit*9,b.Height-9),7,Color.FromArgb(18,row.Hue),Color.FromArgb(30,row.Hue));
  Badge(g,Sign(row.State),row.State,Strong,new Rectangle(5,b.Top,unit*9,b.Height),row.Hue);
  bool done=row.State=="完了";
  string path=done?row.Detail.Split('\r')[0].Substring("解凍完了   ".Length):"";
  string note=done?"→  "+Path.GetFileName(path):row.State=="失敗"?row.Detail:row.State=="要確認"?"詳細を確認":"";
  TextAt(g,row.Name,Font,new Rectangle(unit*10+4,b.Top,(note==""?b.Width:b.Width*3/5)-unit*11,b.Height),Ink);
  if(note!="")TextAt(g,note,SmallText,new Rectangle(b.Width*3/5,b.Top,b.Width*2/5-2*unit,b.Height),Muted);
  TextAt(g,"›",Head,new Rectangle(b.Width-2*unit,b.Top,2*unit,b.Height),Muted);
  e.DrawFocusRectangle();
 }
 public Hiraku():this(false){}
 Hiraku(bool shell){
  if(shell){shellOnly=true;status=new Label();Disposed+=delegate{status.Dispose();};return;}
  Style(this,"Dadbazip   /   0.7.0",569);ClientSize=new Size(582,569);DoubleBuffered=true;KeyPreview=true;
  AllowDrop=true;
  Put(this,new Brand(),"",26,15,38,38);
  Put(this,new Label{Font=Head,TextAlign=ContentAlignment.MiddleLeft},"Dadbazip",72,14,145,39);
  settings=ActionButton(this,"設定",373,17,83,Options);
  ActionButton(this,"ヘルプ",460,17,96,Guide);
  zone=Put(this,new DropZone(),"",26,68,530,166);
  choose=ActionButton(zone,"書庫を選択…",184,120,162,Choose);
  choose.Height=34;zone.Click+=delegate{choose.PerformClick();};
  DestinationCard();
  open=Put(this,new CheckBox{Checked=OpenAfter,ForeColor=Muted,Font=SmallText},"解凍後にフォルダを開く",28,403,226,28);
  var danger=Mark(this,"\uE74D","",340,403,215,28,SmallText,Muted);
  Action refresh=delegate{
   danger.Text=Bin?"成功した元書庫をごみ箱へ":"元書庫を残す";
   danger.ForeColor=((Control)danger.Tag).ForeColor=Bin?Color.FromArgb(255,147,153):Muted;
   ((Control)danger.Tag).AccessibleName=danger.Text;
   ((Control)danger.Tag).Text=Bin?"\uE74D":"\uEA18";
   UpdatePlan();
  };
  refresh();settings.Click+=delegate{refresh();};
  open.CheckedChanged+=delegate{
   if(OpenAfter==open.Checked)return;
   bool old=OpenAfter;OpenAfter=open.Checked;
   try{ReloadTargets(false);refresh();}catch{OpenAfter=old;open.Checked=old;MessageBox.Show(this,"設定を保存できませんでした。");}
  };
  status=Mark(this,"\uF0E3","処理一覧",26,434,445,30,Strong,Ink);
  cancel=ActionButton(this,"中止",471,431,85,delegate{stop=true;status.Text="中止しています…";});cancel.Visible=false;
  progress=Put(this,new Panel{BackColor=Rule,Visible=false,AccessibleName="処理済みの割合"},"",26,466,530,3);
  fill=Put(progress,new Panel{BackColor=Blue},"",0,0,0,3);
  log=Put(this,new ListBox{BorderStyle=BorderStyle.None,DrawMode=DrawMode.OwnerDrawFixed,ItemHeight=29,IntegralHeight=false,AccessibleName="処理一覧。Enter キーで詳細"},"",26,471,530,88);
  log.DrawItem+=DrawRow;log.DoubleClick+=delegate{Details();};
  log.KeyDown+=(s,e)=>{if(e.KeyCode==Keys.Enter){e.SuppressKeyPress=true;Details();}};
  log.Visible=false;
  var empty=Put(this,new Card(),"",26,471,530,80);
  Mark(empty,"\uE823","ドロップするとすぐに解凍します",145,21,334,37,Font,Muted);
  log.Tag=empty;
  Disposed+=delegate{tips.Dispose();};
  tips.SetToolTip(log,"ダブルクリックまたは Enter で詳細を表示");
  tips.SetToolTip(choose,"複数選択できます  (Ctrl + O)");
  tips.SetToolTip(open,"成功した解凍先を 1 回だけ開きます");
  tips.SetToolTip(settings,"解凍先、パスワード、ごみ箱、右クリックの設定");
  tips.SetToolTip(manual,"今回だけ使うフォルダを指定します");
  FormClosing+=(s,e)=>{if(Busy){stop=true;e.Cancel=true;}};
  KeyDown+=(s,e)=>{if(e.KeyCode==Keys.F1){Guide();e.SuppressKeyPress=true;}else if(e.Control&&e.KeyCode==Keys.O){choose.PerformClick();e.SuppressKeyPress=true;}else if(e.KeyCode==Keys.Escape&&Busy)cancel.PerformClick();};
  Shown+=delegate{log.ItemHeight=log.Height/3;choose.Focus();};
 }
 void Choose(){
  if(Busy)return;
  using(var d=new OpenFileDialog{Multiselect=true,Filter="書庫|*.zip;*.7z;*.rar",RestoreDirectory=true}){
   if(d.ShowDialog(this)==DialogResult.OK)Run(d.FileNames);
  }
 }
 public static string OpenTarget(List<string> paths,bool enabled){
  if(!enabled||paths.Count==0)return null;
  if(paths.Count==1)return paths[0];
  string parent=Path.GetDirectoryName(paths[0]);
  return paths.All(p=>String.Equals(parent,Path.GetDirectoryName(p),StringComparison.OrdinalIgnoreCase))?parent:null;
 }
 public static bool Reveal(List<string> paths,bool enabled,Action<string> show){
  try{
   string p=OpenTarget(paths,enabled);if(p==null)return true;
   if(!Local(p)||!Directory.Exists(p))return false;
   show(p);return true;
  }catch{return false;}
 }
 static void Browse(string p){
  var info=new System.Diagnostics.ProcessStartInfo(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"explorer.exe"),"\""+p+"\""){UseShellExecute=false};
  using(var proc=System.Diagnostics.Process.Start(info)){}
 }
 public async void Run(string[] files){await RunBatch(files);}
 async System.Threading.Tasks.Task RunBatch(string[] files){
  if(Busy||files==null||files.Length==0)return;
  string selected=Route();
  if(selected!=null&&!Available(selected)){
   quick=false;status.Text="展開先を確認してください";
   MessageBox.Show(shellOnly?null:this,"利用できるローカルフォルダを選んでください。\r\n"+selected,"解凍先の確認");return;
  }
  Busy=true;stop=false;Success=0;rows.Clear();
  if(!shellOnly){
  UpdatePlan();settings.Enabled=card.Enabled=zone.Enabled=open.Enabled=false;cancel.Visible=true;
  ((Panel)log.Tag).Visible=false;log.Visible=true;log.Items.Clear();
  log.BeginUpdate();
  }
  var outputs=new List<string>();int failed=0,skipped=0,attention=0;
  foreach(string file in files){var row=new Row{Name=Path.GetFileName(file)};rows.Add(row);if(!shellOnly)log.Items.Add(row);}
  if(!shellOnly)log.EndUpdate();
  using(var meter=new Meter(this,files.Length)){
  if(!shellOnly)progress.Visible=true;
  for(int i=0;i<files.Length;i++){
   if(!shellOnly)fill.Width=(int)((long)progress.Width*i/files.Length);
   if(stop){Change(i,"中止",Muted,"未処理");skipped++;continue;}
   status.Text="解凍中   "+(i+1)+" / "+files.Length;
   Change(i,"処理中",Blue,"展開と整合性確認を実行中");
   try{
    string src=Path.GetFullPath(files[i]);if(!Local(src))throw new IOException();
    string dst=selected??Path.GetDirectoryName(src);
    meter.Next(i,src);
    var done=await ProcessArchive(src,dst,()=>stop?1:0,retry=>{meter.Pause();try{return Ask(src,retry);}finally{meter.Resume();}},recycle);
    int code=done.Code;
    if(code==0){
     Success++;outputs.Add(done.Output);
     string warning=done.SaveFailed?"パスワード保存失敗。元書庫を保持。":done.Unverified?"原本または展開結果の再確認ができないため、ごみ箱への移動を見送りました。両方の場所を確認してください。":done.RecycleFailed?"ごみ箱への移動を確認できません。元の場所とごみ箱を確認してください。":"";
     if(warning!=""){attention++;quick=false;}
     Change(i,warning==""?"完了":"要確認",warning==""?Color.FromArgb(94,230,193):Color.FromArgb(255,202,115),"解凍完了   "+done.Output+(done.Recycled?"\r\nごみ箱へ移動済み":"")+"\r\n"+warning);
    }else if(code==8){
     attention++;quick=false;stop=true;
     Change(i,"要確認",Color.FromArgb(255,202,115),"設定の変更を検出しました。元書庫を保持し、後続を中止しました。");
    }else if(code==7){
     attention++;quick=false;stop=true;
     string warning=done.CleanupWarning;
     Change(i,"要確認",Color.FromArgb(255,147,153),warning);
     meter.Pause();if(!shellOnly)MessageBox.Show(this,warning,"作業フォルダの確認",MessageBoxButtons.OK,MessageBoxIcon.Warning);
    }else if(code==6){skipped++;Change(i,"中止",Muted,"元書庫を保持しました");}
    else{
     failed++;Change(i,"失敗",Color.FromArgb(255,147,153),new[]{"","非対応または破損","パスワード不一致または破損","安全制限・パスを確認","エンジンエラー","容量・権限・重複を確認"}[code]);
    }
   }catch{failed++;Change(i,"失敗",Color.FromArgb(255,147,153),"処理できませんでした。場所とアクセス権を確認してください。");}
  }
  }
  if(!shellOnly){progress.Visible=false;ResultHint(outputs);}
  status.Text="完了 "+Success+" 件"+(attention>0?"    要確認 "+attention+" 件":"")+(failed>0?"    失敗 "+failed+" 件":"")+(skipped>0?"    中止 "+skipped+" 件":"");
  bool displayFailed=!Reveal(outputs,OpenAfter,Browse);
  if(displayFailed){quick=false;status.Text+="    •    フォルダ表示失敗";}
  if(!shellOnly){cancel.Visible=false;settings.Enabled=card.Enabled=zone.Enabled=open.Enabled=true;}Busy=false;
  if(shellOnly&&(failed>0||attention>0||displayFailed))ShellReport();
  if(quick&&!stop&&Success==files.Length)Close();quick=false;
 }
}
