package MBFZ3_Mar23MERGED__fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3881")]
   public dynamic class BloodSpurt_81 extends MovieClip
   {
      
      public function BloodSpurt_81()
      {
         super();
         addFrameScript(0,this.frame1,1,this.frame2,10,this.frame11);
      }
      
      internal function frame1() : *
      {
         gotoAndPlay(int(Math.random() * totalFrames) + 1);
      }
      
      internal function frame2() : *
      {
         rotation = Math.random() * 360;
      }
      
      internal function frame11() : *
      {
         gotoAndPlay(2);
      }
   }
}

