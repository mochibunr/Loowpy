using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Threading.Tasks;
using Loowpy.UI.ViewModels.Settings;

namespace Loowpy.UI.Elements.Settings.Pages
{
    /// <summary>
    /// Interaction logic for LoowpyPage.xaml
    /// </summary>
    public partial class LoowpyPage
    {
        public LoowpyPage()
        {
            DataContext = new LoowpyViewModel();
            InitializeComponent();
        }
    }
}
