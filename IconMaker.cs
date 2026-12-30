using System;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
class IconMaker {
 static void Main(){
  int[] sizes={16,24,32,48,64};var images=new byte[sizes.Length][];
  for(int i=0;i<sizes.Length;i++){
   int n=sizes[i];using(var bmp=new Bitmap(n,n))using(var g=Graphics.FromImage(bmp))using(var m=new MemoryStream()){
    g.SmoothingMode=SmoothingMode.AntiAlias;g.ScaleTransform(n/64f,n/64f);
    Point[] plate={new Point(4,3),new Point(47,3),new Point(61,17),new Point(61,49),new Point(49,61),new Point(4,61)};
    using(var bg=new SolidBrush(Color.FromArgb(16,27,45)))
    using(var edge=new Pen(Color.FromArgb(77,181,255),3))
    using(var bolt=new LinearGradientBrush(new Point(14,58),new Point(56,5),Color.FromArgb(16,121,251),Color.FromArgb(102,226,255))){
     g.FillPolygon(bg,plate);g.DrawPolygon(edge,plate);
     for(int j=0;j<5;j++)g.FillRectangle(Brushes.White,12+(j%2)*7,10+j*6,7,4);
     g.FillPolygon(bolt,new[]{new Point(55,6),new Point(23,36),new Point(32,36),new Point(9,59),new Point(51,29),new Point(40,29)});
    }
    bmp.Save(m,System.Drawing.Imaging.ImageFormat.Png);images[i]=m.ToArray();
   }
  }
  using(var w=new BinaryWriter(File.Create("Dadbazip.ico"))){
   w.Write((short)0);w.Write((short)1);w.Write((short)sizes.Length);int off=6+16*sizes.Length;
   for(int i=0;i<sizes.Length;i++){w.Write((byte)sizes[i]);w.Write((byte)sizes[i]);w.Write((short)0);w.Write((short)1);w.Write((short)32);w.Write(images[i].Length);w.Write(off);off+=images[i].Length;}
   foreach(var b in images)w.Write(b);
  }
 }
}