package MBFZ3_Mar23MERGED__fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol927")]
   public dynamic class MuzzleFlash_MG_451 extends MovieClip
   {
      
      public function MuzzleFlash_MG_451()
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

