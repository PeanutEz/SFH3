package MBFZ3_Mar23MERGED__fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3224")]
   public dynamic class LampSwing_225 extends MovieClip
   {
      
      public function LampSwing_225()
      {
         super();
         addFrameScript(0,this.frame1,102,this.frame103);
      }
      
      internal function frame1() : *
      {
         gotoAndPlay(int(Math.random() * totalFrames) + 1);
      }
      
      internal function frame103() : *
      {
         gotoAndPlay(2);
      }
   }
}

