package MBFZ3_Mar23MERGED__fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol910")]
   public dynamic class MuzzleFlash_Shotgun_164 extends MovieClip
   {
      
      public function MuzzleFlash_Shotgun_164()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         gotoAndStop(UT.irand(1,totalFrames));
      }
   }
}

