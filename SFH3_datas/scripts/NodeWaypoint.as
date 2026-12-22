package
{
   import flash.display.MovieClip;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3025")]
   public class NodeWaypoint extends MovieClip
   {
      
      public var txt_con:TextField;
      
      public var txt_id:TextField;
      
      public var arena:Arena;
      
      public var id:String;
      
      public var con:String;
      
      public var connects:Array;
      
      public var actionBoxes:Array;
      
      public function NodeWaypoint()
      {
         super();
         this.actionBoxes = new Array();
         this.connects = new Array();
         var tname:Array = name.split("_");
         this.id = tname[0];
         this.con = tname[1];
         this.txt_id.text = this.id.toUpperCase();
         this.txt_con.text = this.con;
         visible = false;
      }
      
      public function setConnectors(_ob:Object) : void
      {
         for(var i:uint = 0; i < this.con.length; i++)
         {
            this.connects.push(_ob[this.con.charAt(i)]);
         }
      }
      
      public function showConnectors(_show:Boolean) : void
      {
         var i:uint = 0;
         if(_show)
         {
            for(i = 0; i < this.connects.length; i++)
            {
               this.arena.botCont.graphics.lineStyle(3,16776960,0.3);
               this.arena.botCont.graphics.moveTo(x,y - 20);
               this.arena.botCont.graphics.lineTo((x + this.connects[i].x) * 0.5,(y + this.connects[i].y) * 0.5 - 20);
            }
            for(i = 0; i < this.actionBoxes.length; i++)
            {
               this.arena.botCont.graphics.lineStyle(3,16751103,0.3);
               this.arena.botCont.graphics.moveTo(x,y - 20);
               this.arena.botCont.graphics.lineTo(this.actionBoxes[i].x + this.actionBoxes[i].width / 2,this.actionBoxes[i].y + this.actionBoxes[i].height / 2);
            }
         }
         else
         {
            this.arena.botCont.graphics.clear();
         }
      }
      
      public function setActionBox(_ab:NodeAiAction) : void
      {
         this.actionBoxes.push(_ab);
      }
   }
}

