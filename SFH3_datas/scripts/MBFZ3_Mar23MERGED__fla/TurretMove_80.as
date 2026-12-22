package MBFZ3_Mar23MERGED__fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3875")]
   public dynamic class TurretMove_80 extends MovieClip
   {
      
      public function TurretMove_80()
      {
         super();
         addFrameScript(19,this.frame20,36,this.frame37);
      }
      
      internal function frame20() : *
      {
         SH.playSound(S_Deploy);
      }
      
      internal function frame37() : *
      {
         stop();
      }
   }
}

